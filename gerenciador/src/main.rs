#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod borda;
mod estilo;
mod nucleo;

use eframe::egui::*;
use estilo::{Botao, icone, *};
use nucleo::{Aparencia, Aplicativo, Chave, Config, Erro, Instancia};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const TITULO: &str = "Gerenciador do ChatGPT";

#[derive(Clone, Copy, PartialEq)]
enum Aba {
    Perfis,
    Novo,
    Sessoes,
    Ajustes,
}

#[derive(Clone)]
enum Acao {
    Abrir(Chave),
    Parar(Chave),
    Excluir(Chave),
}

impl Acao {
    fn chave(&self) -> &Chave {
        match self {
            Acao::Abrir(c) | Acao::Parar(c) | Acao::Excluir(c) => c,
        }
    }
}

enum Dialogo {
    Confirmar(Acao),
    Editar(Chave, Aparencia),
    ComoFunciona,
    Sobre,
}

#[derive(Clone, PartialEq)]
struct Retrato {
    slugs: Vec<String>,
    instancias: Vec<Instancia>,
    app: Option<Aplicativo>,
}

enum Evento {
    Retrato(Retrato),
    Terminou(Acao, Result<(), Erro>),
}

struct Gerenciador {
    raiz: PathBuf,
    config: Config,
    retrato: Option<Retrato>,
    aba: Aba,
    dialogo: Option<Dialogo>,
    novo: Aparencia,
    focar_nome: bool,
    ocupados: HashSet<Chave>,
    aviso: Option<(Erro, Instant)>,
    eventos: Receiver<Evento>,
    emissor: Sender<Evento>,
    acordar: Sender<()>,
}

fn main() {
    if std::env::args().any(|a| a == borda::ARGUMENTO) {
        return borda::executar(nucleo::raiz());
    }
    if nucleo::ativar_janela(TITULO) {
        return;
    }
    let icone = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icone.png"))
        .expect("ícone embutido válido");
    let opcoes = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title(TITULO)
            .with_icon(icone)
            .with_inner_size([620.0, 540.0])
            .with_min_inner_size([560.0, 420.0])
            .with_decorations(false),
        centered: true,
        ..Default::default()
    };
    let r = eframe::run_native(
        "gerenciador-chatgpt",
        opcoes,
        Box::new(|cc| Ok(Box::new(Gerenciador::novo(&cc.egui_ctx)))),
    );
    if let Err(e) = r {
        nucleo::mostrar_erro_fatal(&format!("Não foi possível abrir a janela: {e}"));
    }
}

fn duracao(inicio: u64) -> String {
    let agora = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let min = agora.saturating_sub(inicio) / 60;
    if min < 60 { format!("{min} min") } else { format!("{} h {:02} min", min / 60, min % 60) }
}

impl Gerenciador {
    fn novo(ctx: &Context) -> Self {
        estilo::aplicar(ctx);
        let raiz = nucleo::raiz();
        let (emissor, eventos) = channel();
        let (acordar, sinal) = channel();
        // A varredura roda fora da interface e só a acorda quando algo muda.
        let (r, e, c) = (raiz.clone(), emissor.clone(), ctx.clone());
        std::thread::spawn(move || {
            let mut anterior = None;
            loop {
                let slugs = nucleo::listar(&r);
                let instancias = nucleo::varrer(&r, &slugs);
                let config = nucleo::carregar(&r);
                if instancias.iter().any(|i| config.aparencia(&i.chave).espessura > 0) {
                    borda::garantir();
                }
                let novo = Retrato { slugs, instancias, app: nucleo::aplicativo() };
                if anterior.as_ref() != Some(&novo) {
                    anterior = Some(novo.clone());
                    if e.send(Evento::Retrato(novo)).is_err() {
                        return;
                    }
                    c.request_repaint();
                }
                if sinal.recv_timeout(Duration::from_millis(1500)) == Err(RecvTimeoutError::Disconnected) {
                    return;
                }
            }
        });
        Self {
            config: nucleo::carregar(&raiz),
            raiz,
            retrato: None,
            aba: Aba::Perfis,
            dialogo: None,
            novo: Aparencia::default(),
            focar_nome: false,
            ocupados: HashSet::new(),
            aviso: None,
            eventos,
            emissor,
            acordar,
        }
    }

    fn t<'a>(&self, pt: &'a str, en: &'a str) -> &'a str {
        if self.config.ingles { en } else { pt }
    }

    fn textos_borda(&self) -> [&'static str; 3] {
        if self.config.ingles {
            ["Border color", "Custom", "Thickness (0 = no border)"]
        } else {
            ["Cor da borda", "Outra cor", "Espessura (0 = sem borda)"]
        }
    }

    fn chaves(&self) -> Vec<Chave> {
        let mut lista: Vec<Chave> =
            self.retrato.iter().flat_map(|r| r.slugs.iter().cloned().map(Some)).collect();
        lista.sort_by_key(|c| self.config.aparencia(c).nome.to_lowercase());
        lista.insert(0, None);
        lista
    }

    fn instancia(&self, chave: &Chave) -> Option<&Instancia> {
        self.retrato.as_ref()?.instancias.iter().find(|i| &i.chave == chave)
    }

    fn avisar(&mut self, e: Erro) {
        self.aviso = Some((e, Instant::now()));
    }

    fn salvar(&mut self) {
        if let Err(e) = nucleo::salvar(&self.raiz, &self.config) {
            self.avisar(e);
        }
    }

    fn executar(&mut self, ctx: &Context, acao: Acao) {
        if !self.ocupados.insert(acao.chave().clone()) {
            return;
        }
        let (raiz, emissor, acordar, ctx) =
            (self.raiz.clone(), self.emissor.clone(), self.acordar.clone(), ctx.clone());
        std::thread::spawn(move || {
            let r = match &acao {
                Acao::Abrir(c) => nucleo::abrir(&raiz, c),
                Acao::Parar(c) => nucleo::parar(&raiz, c),
                Acao::Excluir(Some(slug)) => nucleo::excluir(&raiz, slug),
                Acao::Excluir(None) => Ok(()), // a conta principal nunca é excluída
            };
            let _ = acordar.send(());
            let _ = emissor.send(Evento::Terminou(acao, r));
            ctx.request_repaint();
        });
    }

    fn receber(&mut self) {
        while let Ok(e) = self.eventos.try_recv() {
            match e {
                Evento::Retrato(r) => self.retrato = Some(r),
                Evento::Terminou(acao, resultado) => {
                    self.ocupados.remove(acao.chave());
                    match (acao, resultado) {
                        (_, Err(e)) => self.avisar(e),
                        (Acao::Excluir(Some(slug)), Ok(())) => {
                            self.config.perfis.remove(&slug);
                            if let Some(r) = &mut self.retrato {
                                r.slugs.retain(|s| s != &slug);
                            }
                            self.salvar();
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    // ------------------------------------------------------------ moldura

    fn barra_titulo(&mut self, ui: &mut Ui) {
        let (r, barra) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::click_and_drag());
        let maximizada = ui.input(|i| i.viewport().maximized.unwrap_or(false));
        if barra.drag_started_by(PointerButton::Primary) {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if barra.double_clicked() {
            ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(!maximizada));
        }
        let p = ui.painter();
        // Marca própria: duas janelas sobrepostas.
        let m = Rect::from_min_size(r.left_top() + vec2(16.0, 14.0), vec2(24.0, 24.0));
        p.rect_filled(Rect::from_min_size(m.min + vec2(6.0, 0.0), vec2(18.0, 16.0)), 3.0, Color32::from_rgb(0x1f, 0x6a, 0x5a));
        p.rect_filled(Rect::from_min_size(m.min + vec2(0.0, 6.0), vec2(19.0, 18.0)), 3.0, DESTAQUE);
        for (y, l) in [(12.0, 11.0), (17.0, 7.0)] {
            p.rect_filled(Rect::from_min_size(m.min + vec2(4.0, y), vec2(l, 2.0)), 1.0, SOBRE_DESTAQUE);
        }
        texto_em(p, pos2(r.left() + 52.0, r.center().y), 220.0, self.t(TITULO, "ChatGPT Manager"), forte(14.5), DOURADO);

        let area = UiBuilder::new().max_rect(r).layout(Layout::right_to_left(Align::Center));
        ui.scope_builder(area, |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let controle = |ui: &mut Ui, icone, rotulo| {
                let tamanho = vec2(44.0, 34.0);
                Botao { icone, rotulo, tamanho, glifo: 10.0, fundo: Color32::TRANSPARENT, ..Default::default() }.mostrar(ui)
            };
            ui.add_space(4.0);
            if controle(ui, icone::FECHAR, self.t("Fechar", "Close")).clicked() {
                ui.ctx().send_viewport_cmd(ViewportCommand::Close);
            }
            let (i, rotulo) = if maximizada {
                (icone::RESTAURAR, self.t("Restaurar", "Restore"))
            } else {
                (icone::MAXIMIZAR, self.t("Maximizar", "Maximize"))
            };
            if controle(ui, i, rotulo).clicked() {
                ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(!maximizada));
            }
            if controle(ui, icone::MINIMIZAR, self.t("Minimizar", "Minimize")).clicked() {
                ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true));
            }
            ui.add_space(6.0);

            let menu = |icone, texto, rotulo| Botao {
                icone,
                texto,
                rotulo,
                seta: true,
                fundo: Color32::TRANSPARENT,
                ..Default::default()
            };
            let sigla = if self.config.ingles { "EN" } else { "PT" };
            let b = menu(icone::GLOBO, sigla, self.t("Idioma", "Language")).mostrar(ui);
            Popup::menu(&b).show(|ui| {
                for (ingles, nome) in [(false, "Português"), (true, "English")] {
                    let marca = if self.config.ingles == ingles { icone::CERTO } else { "" };
                    if item_menu(ui, marca, nome, TEXTO, true) {
                        self.config.ingles = ingles;
                        self.salvar();
                    }
                }
            });
            let b = menu(icone::AJUDA, self.t("Ajuda", "Help"), "").mostrar(ui);
            Popup::menu(&b).show(|ui| {
                if item_menu(ui, icone::AJUDA, self.t("Como funciona", "How it works"), TEXTO, true) {
                    self.dialogo = Some(Dialogo::ComoFunciona);
                }
                if item_menu(ui, icone::INFO, self.t("Sobre", "About"), TEXTO, true) {
                    self.dialogo = Some(Dialogo::Sobre);
                }
            });
        });
    }

    fn abas(&mut self, ui: &mut Ui) {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
        ui.painter().hline(r.x_range(), r.bottom(), Stroke::new(1.0, LINHA));
        let area = UiBuilder::new().max_rect(r).layout(Layout::left_to_right(Align::Center));
        ui.scope_builder(area, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.add_space(4.0);
            for (aba, icone, texto) in [
                (Aba::Perfis, "", self.t("Perfis", "Profiles")),
                (Aba::Novo, icone::MAIS, self.t("Novo perfil", "New profile")),
                (Aba::Sessoes, icone::SESSOES, self.t("Sessões", "Sessions")),
                (Aba::Ajustes, icone::AJUSTES, self.t("Configurações", "Settings")),
            ] {
                let ativa = self.aba == aba;
                let cor = if ativa { TEXTO } else { SUAVE };
                let b = Botao { icone, texto, cor, fundo: Color32::TRANSPARENT, ..Default::default() }.mostrar(ui);
                if ativa {
                    let linha = Rect::from_x_y_ranges(b.rect.x_range().shrink(8.0), r.bottom() - 2.0..=r.bottom() + 1.0);
                    ui.painter().rect_filled(linha, 1.0, DESTAQUE);
                }
                if b.clicked() {
                    self.ir_para(aba);
                }
            }
        });
    }

    fn ir_para(&mut self, aba: Aba) {
        self.aba = aba;
        self.focar_nome = aba == Aba::Novo;
    }

    fn rodape(&self, ui: &mut Ui) {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
        let p = ui.painter();
        p.hline(r.x_range(), r.top(), Stroke::new(1.0, LINHA));
        let (estado, cor) = match &self.retrato {
            None => (self.t("Procurando o ChatGPT…", "Looking for ChatGPT…"), SUAVE),
            Some(r) if r.app.is_some() => (self.t("ChatGPT detectado", "ChatGPT detected"), TEXTO),
            _ => (self.t("ChatGPT não encontrado", "ChatGPT not found"), PERIGO),
        };
        p.text(r.left_center() + vec2(20.0, 0.0), Align2::LEFT_CENTER, estado, normal(12.0), cor);
        let n = self.retrato.as_ref().map_or(0, |r| r.instancias.len());
        let total = match (n, self.config.ingles) {
            (1, false) => "1 instância ativa".into(),
            (1, true) => "1 active instance".into(),
            (_, false) => format!("{n} instâncias ativas"),
            (_, true) => format!("{n} active instances"),
        };
        p.text(r.right_center() - vec2(18.0, 0.0), Align2::RIGHT_CENTER, total, normal(12.0), SUAVE);
    }

    // --------------------------------------------------------------- abas

    /// Botões "Trazer à frente"/"Abrir" e "Parar", da direita para a esquerda.
    fn botoes_perfil(&mut self, ui: &mut Ui, chave: &Chave, aberto: bool) {
        let livre = !self.ocupados.contains(chave) && self.retrato.is_some();
        let nome = self.config.aparencia(chave).nome;
        ui.add_enabled_ui(livre, |ui| {
            if aberto {
                let b = Botao {
                    icone: icone::PARAR,
                    texto: self.t("Parar", "Stop"),
                    rotulo: &format!("{}: {nome}", self.t("Parar", "Stop")),
                    tamanho: vec2(88.0, 32.0),
                    ..Default::default()
                };
                if b.mostrar(ui).clicked() {
                    self.dialogo = Some(Dialogo::Confirmar(Acao::Parar(chave.clone())));
                }
            }
            let instalado = self.retrato.as_ref().is_some_and(|r| r.app.is_some());
            let (icone, texto) = if aberto {
                (icone::JANELAS, self.t("Trazer à frente", "Bring to front"))
            } else {
                (icone::ABRIR, self.t("Abrir", "Open"))
            };
            ui.add_enabled_ui(instalado, |ui| {
                let tamanho = vec2(if aberto { 142.0 } else { 100.0 }, 32.0);
                let rotulo = &format!("{texto}: {nome}");
                let b = Botao { icone, texto, rotulo, tamanho, fundo: DESTAQUE, cor: SOBRE_DESTAQUE, ..Default::default() };
                if b.mostrar(ui).clicked() {
                    self.executar(ui.ctx(), Acao::Abrir(chave.clone()));
                }
            });
        });
    }

    /// Cartão com emblema, nome e linha de estado; `botoes` entra à direita.
    fn cartao(
        &mut self,
        ui: &mut Ui,
        chave: &Chave,
        detalhe: Option<String>,
        botoes: impl FnOnce(&mut Self, &mut Ui, bool),
    ) {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 60.0), Sense::hover());
        let a = self.config.aparencia(chave);
        let aberto = self.instancia(chave).is_some();
        ui.painter().rect_filled(r, 7.0, CARTAO);
        if a.espessura > 0 {
            let faixa = Rect::from_min_size(r.min + vec2(0.0, 10.0), vec2(4.0, 40.0));
            ui.painter().rect_filled(faixa, 2.0, rgb(a.cor));
        }
        let e = Rect::from_min_size(r.min + vec2(14.0, 10.0), vec2(40.0, 40.0));
        emblema(ui.painter(), e, a.icone);
        if aberto {
            ui.painter().circle(e.right_bottom() - vec2(3.0, 3.0), 5.0, ATIVO, Stroke::new(1.5, CARTAO));
        }
        let area = UiBuilder::new()
            .id_salt(chave)
            .max_rect(r.shrink2(vec2(14.0, 0.0)))
            .layout(Layout::right_to_left(Align::Center));
        let livre_ate = ui
            .scope_builder(area, |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                botoes(self, ui, aberto);
                ui.min_rect().left()
            })
            .inner;

        let x = e.right() + 12.0;
        let reserva = if chave.is_none() { 24.0 } else { 0.0 };
        let largura = (livre_ate - x - 10.0 - reserva).max(20.0);
        let mut job = text::LayoutJob::simple_singleline(a.nome, forte(14.0), TEXTO);
        job.wrap = text::TextWrapping::truncate_at_width(largura);
        let g = ui.painter().layout_job(job);
        let fim = x + g.size().x;
        ui.painter().galley(pos2(x, r.top() + 21.0 - g.size().y / 2.0), g, TEXTO);
        if chave.is_none() {
            let c = pos2(fim + 14.0, r.top() + 21.0);
            ui.painter().circle_filled(c, 8.0, Color32::from_rgb(0x1f, 0x6a, 0x5a));
            ui.painter().text(c, Align2::CENTER_CENTER, "?", forte(11.0), TEXTO);
            ui.interact(Rect::from_center_size(c, vec2(18.0, 18.0)), ui.scope_id().with("principal"), Sense::hover())
                .on_hover_text(self.t(
                    "Conta principal: a instalação normal do ChatGPT, com os dados que você já usava.",
                    "Main account: your regular ChatGPT installation, with your existing data.",
                ));
        }
        let estado = if self.ocupados.contains(chave) {
            self.t("Aguarde…", "Please wait…").to_string()
        } else if let Some(d) = detalhe {
            d
        } else if aberto {
            self.t("Em execução", "Running").into()
        } else {
            self.t("Parado", "Stopped").into()
        };
        texto_em(ui.painter(), pos2(x, r.top() + 41.0), largura + reserva, &estado, normal(12.5), SUAVE);
    }

    fn aba_perfis(&mut self, ui: &mut Ui) {
        for chave in self.chaves() {
            self.cartao(ui, &chave, None, |app, ui, aberto| {
                let ocupado = app.ocupados.contains(&chave);
                let b = Botao {
                    icone: icone::RETICENCIAS,
                    rotulo: &format!("{}: {}", app.t("Mais opções", "More options"), app.config.aparencia(&chave).nome),
                    tamanho: vec2(36.0, 26.0),
                    ..Default::default()
                }
                .mostrar(ui);
                Popup::menu(&b).show(|ui| app.menu_perfil(ui, &chave, aberto || ocupado));
                app.botoes_perfil(ui, &chave, aberto);
            });
        }
        let b = Botao {
            icone: icone::MAIS,
            texto: self.t("Adicionar perfil", "Add a profile"),
            cor: SUAVE,
            fundo: Color32::from_rgb(0x1e, 0x26, 0x23),
            tamanho: vec2(ui.available_width(), 46.0),
            ..Default::default()
        };
        if b.mostrar(ui).clicked() {
            self.ir_para(Aba::Novo);
        }
    }

    fn menu_perfil(&mut self, ui: &mut Ui, chave: &Chave, em_uso: bool) {
        if item_menu(ui, icone::EDITAR, self.t("Editar nome, ícone e borda", "Edit name, icon and border"), TEXTO, true) {
            self.dialogo = Some(Dialogo::Editar(chave.clone(), self.config.aparencia(chave)));
            self.focar_nome = true;
        }
        let Some(slug) = chave else { return };
        if item_menu(ui, icone::PASTA, self.t("Abrir pasta de dados", "Open data folder"), TEXTO, true) {
            nucleo::abrir_pasta(&self.raiz.join(slug));
        }
        let texto = if em_uso {
            self.t("Excluir (pare o perfil antes)", "Delete (stop it first)")
        } else {
            self.t("Excluir perfil", "Delete profile")
        };
        if item_menu(ui, icone::EXCLUIR, texto, PERIGO, !em_uso) {
            self.dialogo = Some(Dialogo::Confirmar(Acao::Excluir(chave.clone())));
        }
    }

    fn aba_novo(&mut self, ui: &mut Ui) {
        quadro(ui, |ui| {
            ui.label(RichText::new(self.t("Nome do perfil", "Profile name")).font(forte(13.5)));
            let dica = self.t("Ex.: Trabalho", "E.g. Work");
            let campo = campo_texto(ui, &mut self.novo.nome, dica);
            if std::mem::take(&mut self.focar_nome) {
                campo.request_focus();
            }
            let enter = campo.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            ui.add_space(6.0);
            ui.label(RichText::new(self.t("Ícone", "Icon")).font(forte(13.5)));
            let rotulo = self.t("Ícone", "Icon");
            escolher_icone(ui, &mut self.novo.icone, rotulo);
            let textos = self.textos_borda();
            ui.label(RichText::new(self.t("Borda da janela", "Window border")).font(forte(13.5)));
            escolher_borda(ui, &mut self.novo.cor, &mut self.novo.espessura, textos);
            ui.add_space(6.0);
            nota(ui, self.t(
                "O perfil terá login, cookies e conversas locais próprios. Na primeira vez que abrir, entre com a outra conta.",
                "The profile gets its own sign-in, cookies and local chats. Sign in with the other account the first time you open it.",
            ));
            ui.add_space(4.0);
            let b = principal(self.t("Criar perfil", "Create profile")).mostrar(ui);
            if b.clicked() || enter {
                match nucleo::criar(&self.raiz, &mut self.config, self.novo.clone()) {
                    Ok(slug) => {
                        if let Some(r) = &mut self.retrato {
                            r.slugs.push(slug);
                        }
                        self.novo = Aparencia::default();
                        self.aviso = None;
                        let _ = self.acordar.send(());
                        self.ir_para(Aba::Perfis);
                    }
                    Err(e) => self.avisar(e),
                }
            }
        });
    }

    fn aba_sessoes(&mut self, ui: &mut Ui) {
        let abertas: Vec<Instancia> = self.retrato.iter().flat_map(|r| r.instancias.clone()).collect();
        if abertas.is_empty() {
            ui.add_space(40.0);
            ui.vertical_centered(|ui| {
                nota(ui, self.t("Nenhum ChatGPT aberto no momento.", "No ChatGPT window is running."));
            });
        }
        for i in abertas {
            let detalhe = format!("PID {}  ·  {}  ·  {} MB", i.pid, duracao(i.inicio), i.memoria_mb);
            self.cartao(ui, &i.chave, Some(detalhe), |app, ui, aberto| {
                app.botoes_perfil(ui, &i.chave, aberto);
            });
        }
        ui.ctx().request_repaint_after(Duration::from_secs(30));
    }

    fn aba_ajustes(&mut self, ui: &mut Ui) {
        quadro(ui, |ui| {
            ui.label(RichText::new(self.t("Idioma", "Language")).font(forte(13.5)));
            ui.horizontal(|ui| {
                for (ingles, texto) in [(false, "Português"), (true, "English")] {
                    let ativo = self.config.ingles == ingles;
                    let (fundo, cor) = if ativo { (DESTAQUE, SOBRE_DESTAQUE) } else { (BOTAO, TEXTO) };
                    if (Botao { texto, fundo, cor, ..Default::default() }).mostrar(ui).clicked() {
                        self.config.ingles = ingles;
                        self.salvar();
                    }
                }
            });
        });
        quadro(ui, |ui| {
            ui.label(RichText::new(self.t("Pasta dos perfis", "Profiles folder")).font(forte(13.5)));
            nota(ui, &self.raiz.display().to_string());
            nota(ui, self.t(
                "Contém os logins das contas. Não compartilhe nem sincronize esta pasta.",
                "It holds the account sign-ins. Do not share or sync this folder.",
            ));
            let b = Botao { icone: icone::PASTA, texto: self.t("Abrir pasta", "Open folder"), ..Default::default() };
            if b.mostrar(ui).clicked() {
                match std::fs::create_dir_all(&self.raiz) {
                    Ok(()) => nucleo::abrir_pasta(&self.raiz),
                    Err(e) => self.avisar(Erro { pt: e.to_string(), en: e.to_string() }),
                }
            }
        });
        quadro(ui, |ui| {
            ui.label(RichText::new("ChatGPT Desktop").font(forte(13.5)));
            match self.retrato.as_ref().and_then(|r| r.app.as_ref()) {
                Some(a) => {
                    nota(ui, &format!("{} {}", self.t("Versão", "Version"), a.versao));
                    nota(ui, &a.exe.display().to_string());
                }
                None => nota(ui, self.t("Instale o ChatGPT pela Microsoft Store.", "Install ChatGPT from the Microsoft Store.")),
            }
        });
    }

    // ----------------------------------------------------------- diálogos

    fn mostrar_dialogo(&mut self, ctx: &Context) {
        let Some(mut dialogo) = self.dialogo.take() else { return };
        let mut fechar = false;
        let moldura = Frame::new()
            .fill(CARTAO)
            .stroke(Stroke::new(1.0, LINHA))
            .corner_radius(9.0)
            .inner_margin(20.0);
        let modal = Modal::new(Id::unique("dialogo")).frame(moldura).show(ctx, |ui| {
            ui.set_width(396.0);
            ui.spacing_mut().item_spacing.y = 10.0;
            let cancelar = Botao { texto: self.t("Cancelar", "Cancel"), ..Default::default() };
            let ok = principal("OK");
            match &mut dialogo {
                Dialogo::Confirmar(acao) => {
                    let nome = self.config.aparencia(acao.chave()).nome;
                    let excluir = matches!(acao, Acao::Excluir(_));
                    let (titulo, corpo, botao) = if excluir {
                        (
                            format!("{} \"{nome}\"?", self.t("Excluir", "Delete")),
                            self.t(
                                "O login e as conversas locais deste perfil irão para a Lixeira. As conversas salvas na conta do ChatGPT não são afetadas.",
                                "This profile's sign-in and local chats will go to the Recycle Bin. Chats saved in the ChatGPT account are not affected.",
                            ),
                            self.t("Excluir", "Delete"),
                        )
                    } else {
                        (
                            format!("{} \"{nome}\"?", self.t("Parar", "Stop")),
                            self.t(
                                "O ChatGPT deste perfil será encerrado. Tarefas do Codex em andamento serão interrompidas.",
                                "This profile's ChatGPT will be closed. Running Codex tasks will be interrupted.",
                            ),
                            self.t("Parar", "Stop"),
                        )
                    };
                    cabecalho(ui, &titulo);
                    nota(ui, corpo);
                    ui.horizontal(|ui| {
                        let b = Botao { texto: botao, fundo: PERIGO, cor: Color32::from_rgb(0x33, 0x0d, 0x07), ..Default::default() };
                        if b.mostrar(ui).clicked() {
                            self.executar(ui.ctx(), acao.clone());
                            fechar = true;
                        }
                        fechar |= cancelar.mostrar(ui).clicked();
                    });
                }
                Dialogo::Editar(chave, a) => {
                    cabecalho(ui, self.t("Editar perfil", "Edit profile"));
                    let campo = campo_texto(ui, &mut a.nome, "");
                    if std::mem::take(&mut self.focar_nome) {
                        campo.request_focus();
                    }
                    let enter = campo.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                    escolher_icone(ui, &mut a.icone, self.t("Ícone", "Icon"));
                    ui.label(RichText::new(self.t("Borda da janela", "Window border")).font(forte(13.5)));
                    escolher_borda(ui, &mut a.cor, &mut a.espessura, self.textos_borda());
                    ui.horizontal(|ui| {
                        if principal(self.t("Salvar", "Save")).mostrar(ui).clicked() || enter {
                            let slugs = self.retrato.as_ref().map_or(vec![], |r| r.slugs.clone());
                            match nucleo::validar_nome(&self.config, &slugs, Some(chave), &a.nome) {
                                Ok(nome) => {
                                    self.config.definir(chave, Aparencia { nome, ..a.clone() });
                                    self.salvar();
                                    fechar = true;
                                }
                                Err(e) => self.avisar(e),
                            }
                        }
                        fechar |= cancelar.mostrar(ui).clicked();
                    });
                }
                Dialogo::ComoFunciona => {
                    cabecalho(ui, self.t("Como funciona", "How it works"));
                    nota(ui, self.t(
                        "Cada perfil abre o mesmo ChatGPT instalado, mas com uma pasta própria para login, cookies e conversas locais do Codex.",
                        "Each profile opens the same installed ChatGPT, with its own folder for sign-in, cookies and local Codex chats.",
                    ));
                    nota(ui, self.t(
                        "Faça login em uma conta por vez. Links abertos pelo navegador podem cair na conta principal.",
                        "Sign in to one account at a time. Links opened from the browser may go to the main account.",
                    ));
                    nota(ui, self.t(
                        "Fechar a janela do ChatGPT o mantém na bandeja; use Parar para encerrá-lo. Fechar este gerenciador não afeta os perfis abertos.",
                        "Closing a ChatGPT window keeps it in the tray; use Stop to end it. Closing this manager does not affect running profiles.",
                    ));
                    fechar |= ok.mostrar(ui).clicked();
                }
                Dialogo::Sobre => {
                    cabecalho(ui, self.t(TITULO, "ChatGPT Manager"));
                    nota(ui, &format!("{} {}", self.t("Versão", "Version"), env!("CARGO_PKG_VERSION")));
                    nota(ui, "Raul Kiaer");
                    nota(ui, self.t("Ferramenta independente, sem vínculo com a OpenAI.", "Independent tool, not affiliated with OpenAI."));
                    fechar |= ok.mostrar(ui).clicked();
                }
            }
        });
        if !fechar && !modal.should_close() {
            self.dialogo = Some(dialogo);
        }
    }

    fn mostrar_aviso(&mut self, ctx: &Context) {
        const TEMPO: Duration = Duration::from_secs(7);
        let Some((e, quando)) = &self.aviso else { return };
        let Some(resta) = TEMPO.checked_sub(quando.elapsed()) else {
            self.aviso = None;
            return;
        };
        let texto = self.t(&e.pt, &e.en).to_string();
        ctx.request_repaint_after(resta);
        let r = Area::new(Id::unique("aviso"))
            .order(Order::Tooltip)
            .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -44.0))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(Color32::from_rgb(0x4a, 0x2a, 0x24))
                    .stroke(Stroke::new(1.0, PERIGO))
                    .corner_radius(7.0)
                    .inner_margin(Margin::symmetric(14, 10))
                    .show(ui, |ui| {
                        ui.set_max_width(460.0);
                        ui.label(RichText::new(texto).font(normal(13.0)));
                    });
            });
        if r.response.interact(Sense::click()).clicked() {
            self.aviso = None;
        }
    }
}

impl eframe::App for Gerenciador {
    fn logic(&mut self, _ctx: &Context, _frame: &mut eframe::Frame) {
        self.receber();
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let janela = ui.max_rect();
        ui.painter().rect_filled(janela, 0.0, FUNDO);
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        self.barra_titulo(ui);
        self.abas(ui);
        let meio = Rect::from_min_max(ui.cursor().min, janela.max - vec2(0.0, 32.0));
        ui.scope_builder(UiBuilder::new().max_rect(meio), |ui| {
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                Frame::new().inner_margin(Margin::symmetric(16, 14)).show(ui, |ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 10.0);
                    match self.aba {
                        Aba::Perfis => self.aba_perfis(ui),
                        Aba::Novo => self.aba_novo(ui),
                        Aba::Sessoes => self.aba_sessoes(ui),
                        Aba::Ajustes => self.aba_ajustes(ui),
                    }
                });
            });
        });
        let base = Rect::from_min_max(pos2(janela.left(), janela.bottom() - 32.0), janela.max);
        ui.scope_builder(UiBuilder::new().max_rect(base), |ui| self.rodape(ui));
        ui.painter().rect_stroke(janela, 0.0, Stroke::new(1.0, LINHA), StrokeKind::Inside);
        self.mostrar_dialogo(&ctx);
        self.mostrar_aviso(&ctx);
        redimensionar(ui, janela);
    }
}

// ------------------------------------------------------------------- auxiliares

fn cabecalho(ui: &mut Ui, texto: &str) {
    ui.label(RichText::new(texto).font(forte(16.0)));
}

fn nota(ui: &mut Ui, texto: &str) {
    ui.add(Label::new(RichText::new(texto).font(normal(13.0)).color(SUAVE)).wrap());
}

fn principal(texto: &str) -> Botao<'_> {
    Botao { texto, fundo: DESTAQUE, cor: SOBRE_DESTAQUE, ..Default::default() }
}

fn quadro(ui: &mut Ui, conteudo: impl FnOnce(&mut Ui)) {
    Frame::new().fill(CARTAO).corner_radius(7.0).inner_margin(16.0).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        conteudo(ui);
    });
}

fn item_menu(ui: &mut Ui, icone: &str, texto: &str, cor: Color32, ativo: bool) -> bool {
    let clicou = ui.add_enabled_ui(ativo, |ui| {
        let tamanho = vec2(230.0, 30.0);
        Botao { icone, texto, cor, tamanho, esquerda: true, fundo: Color32::TRANSPARENT, ..Default::default() }
            .mostrar(ui)
            .clicked()
    });
    if clicou.inner {
        // O menu só se fecha sozinho com o mouse; isto cobre teclado e leitor de tela.
        ui.close();
    }
    clicou.inner
}

/// Sem a moldura do Windows, as bordas de redimensionar são nossas.
fn redimensionar(ui: &Ui, janela: Rect) {
    use viewport::ResizeDirection as D;
    if ui.input(|i| i.viewport().maximized.unwrap_or(false)) {
        return;
    }
    let Some(p) = ui.input(|i| i.pointer.latest_pos()) else { return };
    if !janela.contains(p) {
        return;
    }
    let (o, l) = (p.x < janela.left() + 5.0, p.x > janela.right() - 5.0);
    let (n, s) = (p.y < janela.top() + 5.0, p.y > janela.bottom() - 5.0);
    let (direcao, cursor) = match (n, s, o, l) {
        (true, _, true, _) => (D::NorthWest, CursorIcon::ResizeNorthWest),
        (true, _, _, true) => (D::NorthEast, CursorIcon::ResizeNorthEast),
        (_, true, true, _) => (D::SouthWest, CursorIcon::ResizeSouthWest),
        (_, true, _, true) => (D::SouthEast, CursorIcon::ResizeSouthEast),
        (true, ..) => (D::North, CursorIcon::ResizeNorth),
        (_, true, ..) => (D::South, CursorIcon::ResizeSouth),
        (_, _, true, _) => (D::West, CursorIcon::ResizeWest),
        (_, _, _, true) => (D::East, CursorIcon::ResizeEast),
        _ => return,
    };
    ui.ctx().set_cursor_icon(cursor);
    if ui.input(|i| i.pointer.primary_pressed()) {
        ui.ctx().send_viewport_cmd(ViewportCommand::BeginResize(direcao));
    }
}
