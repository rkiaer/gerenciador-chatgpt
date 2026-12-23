//! Moldura colorida em volta das janelas do ChatGPT de cada perfil.
//!
//! Roda em um processo auxiliar (`--bordas`) para continuar depois que o gerenciador
//! é fechado; termina sozinho quando não há mais nenhum perfil com borda aberto.
//! A moldura é um aro logo acima da janela do ChatGPT, que ignora cliques. Atrás dela,
//! a sombra do ChatGPT escureceria a cor. Maximizada, o aro passa para dentro da janela.

use crate::nucleo::{self, ESPESSURA_MAXIMA};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;
use std::time::Duration;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Threading::{CreateMutexW, OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};

pub const ARGUMENTO: &str = "--bordas";
const TRAVA: PCWSTR = w!("gerenciador-chatgpt-bordas");
const CLASSE: PCWSTR = w!("GerenciadorChatGPTBorda");

#[derive(Clone, Copy, PartialEq)]
struct Alvo {
    janela: isize,
    pid: u32,
    cor: u32,
    espessura: u8,
}

struct Moldura {
    janela: HWND,
    alvo: Alvo,
    /// Posição e modo já aplicados; `None` enquanto escondida.
    aplicado: Option<(RECT, bool)>,
}

/// O que a varredura encontrou, para a thread das janelas.
static ALVOS: Mutex<Vec<Alvo>> = Mutex::new(Vec::new());

thread_local! {
    static MOLDURAS: RefCell<HashMap<isize, Moldura>> = RefCell::default();
    static GANCHOS: RefCell<HashMap<u32, HWINEVENTHOOK>> = RefCell::default();
}

/// Inicia o processo auxiliar, se ainda não estiver rodando.
pub fn garantir() {
    unsafe {
        if let Ok(h) = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, TRAVA) {
            let _ = CloseHandle(h);
            return;
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        let _ = Command::new(exe).arg(ARGUMENTO).spawn();
    }
}

pub fn executar(raiz: PathBuf) {
    unsafe {
        // O identificador fica aberto até o fim do processo: é ele que impede cópias.
        let Ok(_trava) = CreateMutexW(None, false, TRAVA) else { return };
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return;
        }
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(procedimento),
            lpszClassName: CLASSE,
            ..Default::default()
        });
        std::thread::spawn(move || varrer(raiz));
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, None, Some(evento), 0, 0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
        SetTimer(None, 0, 300, None);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            if m.message == WM_TIMER && m.hwnd.is_invalid() {
                atualizar_alvos();
                posicionar_todas();
            } else {
                DispatchMessageW(&m);
            }
        }
    }
}

fn varrer(raiz: PathBuf) {
    let mut vazias = 0;
    while vazias < 4 {
        let config = nucleo::carregar(&raiz);
        let mut alvos = vec![];
        let mut algum = false;
        for i in nucleo::varrer(&raiz, &nucleo::listar(&raiz)) {
            let a = config.aparencia(&i.chave);
            if a.espessura == 0 {
                continue;
            }
            algum = true;
            alvos.extend(nucleo::janelas(i.pid).into_iter().map(|h| Alvo {
                janela: h.0 as isize,
                pid: i.pid,
                cor: a.cor,
                espessura: a.espessura.min(ESPESSURA_MAXIMA),
            }));
        }
        *ALVOS.lock().unwrap() = alvos;
        vazias = if algum { 0 } else { vazias + 1 };
        std::thread::sleep(Duration::from_millis(1200));
    }
    std::process::exit(0);
}

fn atualizar_alvos() {
    let alvos = ALVOS.lock().unwrap().clone();
    MOLDURAS.with_borrow_mut(|molduras| unsafe {
        molduras.retain(|janela, m| {
            // Janela escondida na bandeja sai da varredura, mas ainda existe.
            let fica = alvos.iter().any(|a| a.janela == *janela);
            if !fica {
                let _ = DestroyWindow(m.janela);
            }
            fica
        });
        for a in &alvos {
            if let Some(m) = molduras.get_mut(&a.janela) {
                if m.alvo != *a {
                    m.alvo = *a;
                    m.aplicado = None;
                    pintar(m);
                }
            } else if let Some(m) = criar(*a) {
                molduras.insert(a.janela, m);
            }
        }
    });
    GANCHOS.with_borrow_mut(|ganchos| unsafe {
        ganchos.retain(|pid, g| {
            let fica = alvos.iter().any(|a| a.pid == *pid);
            if !fica {
                let _ = UnhookWinEvent(*g);
            }
            fica
        });
        for a in &alvos {
            // Movimento, tamanho, ordem e visibilidade, só dos processos com borda.
            ganchos.entry(a.pid).or_insert_with(|| {
                SetWinEventHook(
                    EVENT_OBJECT_SHOW, EVENT_OBJECT_LOCATIONCHANGE, None, Some(evento), a.pid, 0,
                    WINEVENT_OUTOFCONTEXT,
                )
            });
        }
    });
}

unsafe fn criar(alvo: Alvo) -> Option<Moldura> {
    unsafe {
        let estilo = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        let janela = CreateWindowExW(
            estilo, CLASSE, &HSTRING::new(), WS_POPUP, 0, 0, 0, 0, None, None, None, None,
        )
        .ok()?;
        let _ = SetLayeredWindowAttributes(janela, COLORREF(0), 255, LWA_ALPHA);
        let m = Moldura { janela, alvo, aplicado: None };
        pintar(&m);
        Some(m)
    }
}

fn pintar(m: &Moldura) {
    unsafe {
        SetWindowLongPtrW(m.janela, GWLP_USERDATA, colorref(m.alvo.cor) as isize);
        let _ = InvalidateRect(Some(m.janela), None, true);
    }
}

fn posicionar_todas() {
    MOLDURAS.with(|m| {
        if let Ok(mut molduras) = m.try_borrow_mut() {
            molduras.values_mut().for_each(|m| unsafe { posicionar(m) });
        }
    });
}

unsafe fn posicionar(m: &mut Moldura) {
    unsafe {
        let alvo = HWND(m.alvo.janela as _);
        // "Cloaked": em outra área de trabalho virtual.
        let mut oculta = 0u32;
        let _ = DwmGetWindowAttribute(alvo, DWMWA_CLOAKED, (&raw mut oculta).cast(), 4);
        let mut r = RECT::default();
        let medida = DwmGetWindowAttribute(
            alvo, DWMWA_EXTENDED_FRAME_BOUNDS, (&raw mut r).cast(), size_of::<RECT>() as u32,
        );
        if !IsWindowVisible(alvo).as_bool() || IsIconic(alvo).as_bool() || oculta != 0 || medida.is_err() {
            if m.aplicado.take().is_some() {
                let _ = ShowWindow(m.janela, SW_HIDE);
            }
            return;
        }
        let dpi = GetDpiForWindow(alvo) as i32;
        let e = (m.alvo.espessura as i32 * dpi / 96).max(1);
        let maximizada = IsZoomed(alvo).as_bool();
        if !maximizada {
            r = RECT { left: r.left - e, top: r.top - e, right: r.right + e, bottom: r.bottom + e };
        }
        let na_ordem = GetWindow(alvo, GW_HWNDPREV) == Ok(m.janela);
        if m.aplicado == Some((r, maximizada)) && na_ordem {
            return;
        }
        let (l, a) = (r.right - r.left, r.bottom - r.top);
        let forma = m.aplicado.map(|(r, z)| (r.right - r.left, r.bottom - r.top, z));
        if forma != Some((l, a, maximizada)) {
            // Diâmetro dos cantos do Windows 11; maximizada, eles são retos.
            let canto = if maximizada { 0 } else { 16 * dpi / 96 };
            let externo = if maximizada { 0 } else { canto + 2 * e };
            // A região arredondada exclui a última linha e coluna, daí o +1.
            let fora = CreateRoundRectRgn(0, 0, l + 1, a + 1, externo, externo);
            // Cobre também a linha de 1 px que o Windows desenha na janela.
            let dentro = CreateRoundRectRgn(e + 1, e + 1, l - e, a - e, canto, canto);
            CombineRgn(Some(fora), Some(fora), Some(dentro), RGN_DIFF);
            let _ = DeleteObject(dentro.into());
            SetWindowRgn(m.janela, Some(fora), true); // a região passa a pertencer à janela
        }
        // Junto de uma janela "sempre visível", a moldura herdaria essa condição.
        let depois_de = GetWindow(alvo, GW_HWNDPREV)
            .ok()
            .filter(|h| GetWindowLongPtrW(*h, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 == 0)
            .unwrap_or(HWND_TOP);
        let mut opcoes = SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_NOOWNERZORDER;
        if na_ordem {
            opcoes |= SWP_NOZORDER;
        }
        let _ = SetWindowPos(m.janela, Some(depois_de), r.left, r.top, l, a, opcoes);
        m.aplicado = Some((r, maximizada));
    }
}

unsafe extern "system" fn evento(
    _: HWINEVENTHOOK, _: u32, h: HWND, objeto: i32, _: i32, _: u32, _: u32,
) {
    if objeto == OBJID_WINDOW.0 && !h.is_invalid() {
        posicionar_todas();
    }
}

unsafe extern "system" fn procedimento(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        if m == WM_ERASEBKGND {
            let mut r = RECT::default();
            let _ = GetClientRect(h, &mut r);
            let pincel = CreateSolidBrush(COLORREF(GetWindowLongPtrW(h, GWLP_USERDATA) as u32));
            FillRect(HDC(wp.0 as _), &r, pincel);
            let _ = DeleteObject(pincel.into());
            return LRESULT(1);
        }
        DefWindowProcW(h, m, wp, lp)
    }
}

/// 0xRRGGBB para o 0x00BBGGRR do Windows.
fn colorref(rgb: u32) -> u32 {
    (rgb & 0xff_ffff).swap_bytes() >> 8
}

#[cfg(test)]
mod testes {
    #[test]
    fn cor_do_windows() {
        assert_eq!(super::colorref(0xff3c31), 0x313cff);
        assert_eq!(super::colorref(0xaa_ff3c31), 0x313cff);
    }
}
