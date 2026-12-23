//! Cores, ícones e componentes visuais.

use eframe::egui::{self, *};
use std::sync::Arc;

pub const FUNDO: Color32 = Color32::from_rgb(0x1a, 0x21, 0x1f);
pub const CARTAO: Color32 = Color32::from_rgb(0x25, 0x2d, 0x2a);
pub const BOTAO: Color32 = Color32::from_rgb(0x32, 0x3b, 0x38);
pub const LINHA: Color32 = Color32::from_rgb(0x36, 0x40, 0x3c);
pub const TEXTO: Color32 = Color32::from_rgb(0xfc, 0xfa, 0xf2);
pub const SUAVE: Color32 = Color32::from_rgb(0xae, 0xb3, 0xaf);
/// Verde água claro: ações principais, com texto escuro.
pub const DESTAQUE: Color32 = Color32::from_rgb(0x7b, 0xc0, 0xaf);
pub const SOBRE_DESTAQUE: Color32 = Color32::from_rgb(0x08, 0x2b, 0x25);
pub const DOURADO: Color32 = Color32::from_rgb(0xd1, 0xc2, 0x7d);
pub const ATIVO: Color32 = Color32::from_rgb(0x3f, 0xb8, 0x8f);
pub const PERIGO: Color32 = Color32::from_rgb(0xe5, 0x8a, 0x7b);

/// Glifos da Segoe Fluent Icons / Segoe MDL2 Assets, fontes do próprio Windows.
pub mod icone {
    pub const AJUDA: &str = "\u{E897}";
    pub const GLOBO: &str = "\u{E774}";
    pub const SETA: &str = "\u{E70D}";
    pub const MINIMIZAR: &str = "\u{E921}";
    pub const MAXIMIZAR: &str = "\u{E922}";
    pub const RESTAURAR: &str = "\u{E923}";
    pub const FECHAR: &str = "\u{E8BB}";
    pub const MAIS: &str = "\u{E710}";
    pub const SESSOES: &str = "\u{E9D9}";
    pub const AJUSTES: &str = "\u{E713}";
    pub const JANELAS: &str = "\u{E7C4}";
    pub const PARAR: &str = "\u{E71A}";
    pub const ABRIR: &str = "\u{E768}";
    pub const RETICENCIAS: &str = "\u{E712}";
    pub const EDITAR: &str = "\u{E70F}";
    pub const PASTA: &str = "\u{E8B7}";
    pub const EXCLUIR: &str = "\u{E74D}";
    pub const INFO: &str = "\u{E946}";
    pub const CERTO: &str = "\u{E73E}";
}

/// Ícones de perfil: glifo, cor de fundo e cor do traço.
const PERFIS: [(&str, u32, u32); 8] = [
    ("\u{E80F}", 0xe3f1ec, 0x1f6a5a), // casa
    ("\u{E821}", 0xf2e3ba, 0x7a5c12), // maleta
    ("\u{E77B}", 0xd9ecee, 0x0d636b), // pessoa
    ("\u{E716}", 0xe6e3f0, 0x55498a), // equipe
    ("\u{E943}", 0xe4e4e4, 0x404040), // código
    ("\u{E7BE}", 0xf6dfd3, 0x9a4a24), // estudo
    ("\u{E734}", 0xf7ecc4, 0x86690c), // estrela
    ("\u{EB51}", 0xf6dade, 0x9c3146), // coração
];
pub const TOTAL_ICONES: usize = PERFIS.len();

fn familia(nome: &str) -> FontFamily {
    FontFamily::Name(nome.into())
}
pub fn normal(t: f32) -> FontId {
    FontId::proportional(t)
}
pub fn forte(t: f32) -> FontId {
    FontId::new(t, familia("forte"))
}
pub fn simbolo(t: f32) -> FontId {
    FontId::new(t, familia("icones"))
}

pub fn aplicar(ctx: &Context) {
    let mut f = FontDefinitions::default();
    let mut incluir = |nome: &str, dados: FontData| {
        f.font_data.insert(nome.into(), Arc::new(dados));
    };
    incluir("geist", FontData::from_static(include_bytes!("../assets/Geist-Regular.ttf")));
    incluir("geist-forte", FontData::from_static(include_bytes!("../assets/Geist-SemiBold.ttf")));
    let fontes = std::env::var("WINDIR").unwrap_or(r"C:\Windows".into()) + r"\Fonts\";
    let simbolos = ["SegoeIcons.ttf", "segmdl2.ttf"]
        .iter()
        .find_map(|n| std::fs::read(format!("{fontes}{n}")).ok());
    let tem_simbolos = simbolos.is_some();
    if let Some(bytes) = simbolos {
        incluir("segoe", FontData::from_owned(bytes));
    }
    let reserva = f.families[&FontFamily::Proportional].clone();
    let com = |primeira: &str| {
        let mut v = vec![primeira.to_string()];
        v.extend(reserva.iter().cloned());
        v
    };
    f.families.insert(FontFamily::Proportional, com("geist"));
    f.families.insert(familia("forte"), com("geist-forte"));
    f.families.insert(familia("icones"), if tem_simbolos { com("segoe") } else { reserva.clone() });
    ctx.set_fonts(f);

    ctx.set_theme(Theme::Dark);
    ctx.all_styles_mut(|s| {
        s.interaction.selectable_labels = false;
        s.spacing.item_spacing = vec2(8.0, 8.0);
        s.spacing.menu_margin = Margin::same(6);
        let v = &mut s.visuals;
        v.panel_fill = FUNDO;
        v.window_fill = CARTAO;
        v.window_stroke = Stroke::new(1.0, LINHA);
        v.override_text_color = Some(TEXTO);
        v.extreme_bg_color = FUNDO;
        v.selection.bg_fill = Color32::from_rgb(0x1f, 0x6a, 0x5a);
        v.selection.stroke = Stroke::new(1.0, DESTAQUE);
        v.text_cursor.stroke.color = DESTAQUE;
    });
}

/// Texto em uma linha, cortado com reticências na largura dada.
pub fn texto_em(p: &Painter, pos: Pos2, largura: f32, texto: &str, fonte: FontId, cor: Color32) {
    let mut job = text::LayoutJob::simple_singleline(texto.into(), fonte, cor);
    job.wrap = text::TextWrapping::truncate_at_width(largura);
    let g = p.layout_job(job);
    p.galley(pos - vec2(0.0, g.size().y / 2.0), g, cor);
}

pub struct Botao<'a> {
    pub icone: &'a str,
    pub texto: &'a str,
    /// Nome para leitores de tela, quando não há texto visível.
    pub rotulo: &'a str,
    pub fundo: Color32,
    pub cor: Color32,
    pub tamanho: Vec2,
    /// Tamanho do ícone.
    pub glifo: f32,
    pub seta: bool,
    pub esquerda: bool,
}

impl Default for Botao<'_> {
    fn default() -> Self {
        Self {
            icone: "",
            texto: "",
            rotulo: "",
            fundo: BOTAO,
            cor: TEXTO,
            tamanho: vec2(0.0, 32.0),
            glifo: 14.0,
            seta: false,
            esquerda: false,
        }
    }
}

impl Botao<'_> {
    /// Largura 0 ajusta o botão ao conteúdo.
    pub fn mostrar(self, ui: &mut Ui) -> Response {
        let ativo = ui.is_enabled();
        let cor = if ativo { self.cor } else { self.cor.gamma_multiply(0.6) };
        let p = ui.painter();
        let i = p.layout_no_wrap(self.icone.into(), simbolo(self.glifo), cor);
        let t = p.layout_no_wrap(self.texto.into(), normal(13.5), cor);
        let s = p.layout_no_wrap(icone::SETA.into(), simbolo(9.0), cor);
        let vao = if self.icone.is_empty() || self.texto.is_empty() { 0.0 } else { 7.0 };
        let mut conteudo = i.size().x + vao + t.size().x;
        if self.seta {
            conteudo += 6.0 + s.size().x;
        }
        let largura = if self.tamanho.x > 0.0 { self.tamanho.x } else { conteudo + 24.0 };
        let (r, resposta) = ui.allocate_exact_size(vec2(largura, self.tamanho.y), Sense::click());
        let nome = if self.rotulo.is_empty() { self.texto } else { self.rotulo };
        resposta.widget_info(|| WidgetInfo::labeled(accesskit::Role::Button, ativo, nome));

        let mut fundo = self.fundo;
        if ativo && resposta.is_pointer_button_down_on() {
            fundo = misturar(fundo, Color32::BLACK, 0.15);
        } else if ativo && resposta.hovered() {
            fundo = misturar(fundo, Color32::WHITE, 0.10);
        } else if !ativo {
            fundo = fundo.gamma_multiply(0.5);
        }
        let p = ui.painter();
        p.rect_filled(r, 5.0, fundo);
        if resposta.has_focus() {
            p.rect_stroke(r, 5.0, Stroke::new(1.5, DOURADO), StrokeKind::Outside);
        }
        let mut x = if self.esquerda { r.left() + 12.0 } else { r.center().x - conteudo / 2.0 };
        // Em listas, o texto alinha mesmo quando o item não tem ícone.
        let coluna = if self.esquerda { 14.0 } else { i.size().x };
        let vao = if self.esquerda { 9.0 } else { vao };
        let texto = t.size().x;
        for (g, l, depois) in [(i, coluna, vao), (t, texto, 6.0)] {
            p.galley(pos2(x, r.center().y - g.size().y / 2.0), g, cor);
            x += l + depois;
        }
        if self.seta {
            p.galley(pos2(x, r.center().y - s.size().y / 2.0), s, cor);
        }
        if ativo { resposta.on_hover_cursor(CursorIcon::PointingHand) } else { resposta }
    }
}

/// Clareia ou escurece; em fundo transparente vira um véu.
fn misturar(c: Color32, com: Color32, quanto: f32) -> Color32 {
    if c == Color32::TRANSPARENT {
        return Color32::from_white_alpha(18);
    }
    let m = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * quanto) as u8;
    Color32::from_rgb(m(c.r(), com.r()), m(c.g(), com.g()), m(c.b(), com.b()))
}

pub fn rgb(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

pub fn emblema(p: &Painter, r: Rect, indice: usize) {
    let (glifo, fundo, traco) = PERFIS[indice.min(TOTAL_ICONES - 1)];
    p.rect_filled(r, 6.0, rgb(fundo));
    p.text(r.center(), Align2::CENTER_CENTER, glifo, simbolo(r.width() * 0.48), rgb(traco));
}

/// Fileira para escolher o ícone do perfil.
pub fn escolher_icone(ui: &mut Ui, escolhido: &mut usize, rotulo: &str) {
    ui.horizontal_wrapped(|ui| {
        for n in 0..TOTAL_ICONES {
            let (r, resposta) = ui.allocate_exact_size(vec2(42.0, 42.0), Sense::click());
            let marcado = *escolhido == n;
            resposta.widget_info(|| {
                WidgetInfo::selected(accesskit::Role::RadioButton, true, marcado, format!("{rotulo} {}", n + 1))
            });
            emblema(ui.painter(), r.shrink(3.0), n);
            if marcado || resposta.has_focus() {
                let cor = if marcado { DESTAQUE } else { DOURADO };
                ui.painter().rect_stroke(r, 8.0, Stroke::new(2.0, cor), StrokeKind::Inside);
            }
            if resposta.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                *escolhido = n;
            }
        }
    });
}

const CORES: [u32; 8] =
    [0x2fbf95, 0xd1c27d, 0x22b8cf, 0x4d8dff, 0x9b7bff, 0xff4d6d, 0xff7a3d, 0xfcfaf2];

/// Cor (sugestões ou livre) e espessura da borda da janela.
pub fn escolher_borda(ui: &mut Ui, cor: &mut u32, espessura: &mut u8, textos: [&str; 3]) {
    let [rotulo_cor, outra, rotulo_espessura] = textos;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for (n, c) in CORES.into_iter().enumerate() {
            let (r, resposta) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
            let marcada = *cor == c;
            resposta.widget_info(|| {
                WidgetInfo::selected(accesskit::Role::RadioButton, true, marcada, format!("{rotulo_cor} {}", n + 1))
            });
            ui.painter().circle_filled(r.center(), 10.0, rgb(c));
            if marcada || resposta.has_focus() {
                ui.painter().circle_stroke(r.center(), 13.0, Stroke::new(2.0, TEXTO));
            }
            if resposta.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                *cor = c;
            }
        }
        ui.add_space(6.0);
        let [_, r, g, b] = cor.to_be_bytes();
        let mut livre = [r, g, b];
        if ui.color_edit_button_srgb(&mut livre).on_hover_text(outra).changed() {
            *cor = u32::from_be_bytes([0, livre[0], livre[1], livre[2]]);
        }
        ui.label(RichText::new(outra).font(normal(13.0)).color(SUAVE));
    });
    ui.horizontal(|ui| {
        let rotulo = ui.label(RichText::new(rotulo_espessura).font(normal(13.0)).color(SUAVE));
        ui.add(Slider::new(espessura, 0..=crate::nucleo::ESPESSURA_MAXIMA).suffix(" px")).labelled_by(rotulo.id);
    });
}

pub fn campo_texto(ui: &mut Ui, valor: &mut String, dica: &str) -> Response {
    let largura = ui.available_width();
    ui.add(
        egui::TextEdit::singleline(valor)
            .font(normal(14.0))
            .hint_text(dica.to_string())
            .char_limit(60)
            .margin(Margin::symmetric(10, 8))
            .background_color(FUNDO)
            .desired_width(largura),
    )
}
