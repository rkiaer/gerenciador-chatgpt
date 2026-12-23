//! Perfis, processos e janelas do ChatGPT Desktop. Não depende da interface.
//!
//! Cada perfil é uma pasta em `~/.chatgpt-contas/<slug>/{codex,perfil}`, o mesmo
//! formato usado pelo script `abrir-chatgpt.ps1`.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use std::{fs, thread};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Storage::Packaging::Appx::{
    GetPackagePathByFullName, GetPackagesByPackageFamily,
};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_TERMINATE, TerminateProcess};
use windows::Win32::UI::Shell::{SHFILEOPSTRUCTW, SHFileOperationW};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, HSTRING, PCWSTR, PWSTR};

const FAMILIA: &str = "OpenAI.Codex_2p2nqsd0c76g0";
const VAR_DADOS: &str = "CODEX_HOME";
const VAR_PERFIL: &str = "CODEX_ELECTRON_USER_DATA_PATH";
const ARQUIVO: &str = "gerenciador.json";

/// `None` é a conta principal (a instalação normal do ChatGPT).
pub type Chave = Option<String>;

/// Mensagem de erro nos dois idiomas da interface.
#[derive(Debug, Clone, PartialEq)]
pub struct Erro {
    pub pt: String,
    pub en: String,
}

fn erro(pt: impl Into<String>, en: impl Into<String>) -> Erro {
    Erro { pt: pt.into(), en: en.into() }
}

fn erro_io(e: std::io::Error) -> Erro {
    erro(format!("Falha ao acessar os arquivos: {e}"), format!("File access failed: {e}"))
}

// ---------------------------------------------------------------- configuração

pub const ESPESSURA_MAXIMA: u8 = 12;

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Aparencia {
    pub nome: String,
    pub icone: usize,
    /// Cor da borda da janela, em 0xRRGGBB.
    pub cor: u32,
    /// Em pixels a 100% de escala; 0 é sem borda.
    pub espessura: u8,
}

impl Default for Aparencia {
    fn default() -> Self {
        Self { nome: String::new(), icone: 1, cor: 0x2fbf95, espessura: 4 }
    }
}

#[derive(Clone, Serialize, Deserialize, Default, PartialEq, Debug)]
#[serde(default)]
pub struct Config {
    pub ingles: bool,
    pub principal: Option<Aparencia>,
    pub perfis: BTreeMap<String, Aparencia>,
}

impl Config {
    pub fn aparencia(&self, chave: &Chave) -> Aparencia {
        match chave {
            None => self.principal.clone().unwrap_or(Aparencia {
                nome: "ChatGPT".into(),
                icone: 0,
                cor: 0x4d8dff,
                ..Default::default()
            }),
            // Pasta criada pelo script: ainda sem nome de exibição.
            Some(slug) => self
                .perfis
                .get(slug)
                .cloned()
                .unwrap_or(Aparencia { nome: slug.clone(), ..Default::default() }),
        }
    }

    pub fn definir(&mut self, chave: &Chave, a: Aparencia) {
        match chave {
            None => self.principal = Some(a),
            Some(slug) => {
                self.perfis.insert(slug.clone(), a);
            }
        }
    }
}

pub fn raiz() -> PathBuf {
    PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default()).join(".chatgpt-contas")
}

pub fn carregar(raiz: &Path) -> Config {
    let arquivo = raiz.join(ARQUIVO);
    let Ok(texto) = fs::read_to_string(&arquivo) else {
        return Config::default();
    };
    serde_json::from_str(&texto).unwrap_or_else(|_| {
        // Guarda o arquivo ilegível em vez de sobrescrevê-lo na próxima gravação.
        let _ = fs::rename(&arquivo, raiz.join("gerenciador.json.invalido"));
        Config::default()
    })
}

pub fn salvar(raiz: &Path, config: &Config) -> Result<(), Erro> {
    fs::create_dir_all(raiz).map_err(erro_io)?;
    let temporario = raiz.join("gerenciador.json.tmp");
    let texto = serde_json::to_string_pretty(config).expect("config serializável");
    fs::write(&temporario, texto).map_err(erro_io)?;
    fs::rename(&temporario, raiz.join(ARQUIVO)).map_err(erro_io)
}

// ---------------------------------------------------------------------- perfis

pub fn slug_valido(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_alphanumeric())
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Pastas de perfil existentes, inclusive as criadas pelo script.
pub fn listar(raiz: &Path) -> Vec<String> {
    let Ok(itens) = fs::read_dir(raiz) else { return vec![] };
    let mut slugs: Vec<String> = itens
        .flatten()
        .filter(|i| i.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|i| i.file_name().into_string().ok())
        .filter(|s| slug_valido(s))
        .collect();
    slugs.sort();
    slugs
}

fn sem_acento(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        outro => outro,
    }
}

/// Nome de pasta seguro e ainda não usado: "Área Técnica" vira "area-tecnica".
pub fn gerar_slug(nome: &str, usados: &[String]) -> String {
    let mut base = String::new();
    for c in nome.to_lowercase().chars().map(sem_acento) {
        if c.is_ascii_alphanumeric() {
            base.push(c);
        } else if !base.is_empty() && !base.ends_with('-') {
            base.push('-');
        }
    }
    base.truncate(32);
    let mut base = base.trim_end_matches('-').to_string();
    // O Windows reserva nomes como CON, NUL e COM1.
    let reservado = ["con", "prn", "aux", "nul"].contains(&base.as_str())
        || (base.len() == 4 && (base.starts_with("com") || base.starts_with("lpt")));
    if base.is_empty() || reservado {
        base = format!("perfil-{base}").trim_end_matches('-').to_string();
    }
    let livre = |s: &str| !usados.iter().any(|u| u.eq_ignore_ascii_case(s));
    if livre(&base) {
        return base;
    }
    (2..).map(|n| format!("{base}-{n}")).find(|s| livre(s)).unwrap()
}

pub fn validar_nome(
    config: &Config,
    slugs: &[String],
    chave: Option<&Chave>,
    nome: &str,
) -> Result<String, Erro> {
    let nome = nome.trim();
    if nome.is_empty() {
        return Err(erro("Digite um nome para o perfil.", "Enter a profile name."));
    }
    if nome.chars().count() > 40 {
        return Err(erro("Use no máximo 40 caracteres.", "Use at most 40 characters."));
    }
    let mut chaves: Vec<Chave> = vec![None];
    chaves.extend(slugs.iter().cloned().map(Some));
    let repetido = chaves.iter().any(|c| {
        Some(c) != chave && config.aparencia(c).nome.to_lowercase() == nome.to_lowercase()
    });
    if repetido {
        return Err(erro("Já existe um perfil com esse nome.", "A profile with this name already exists."));
    }
    Ok(nome.to_string())
}

pub fn criar(raiz: &Path, config: &mut Config, nova: Aparencia) -> Result<String, Erro> {
    let slugs = listar(raiz);
    let nome = validar_nome(config, &slugs, None, &nova.nome)?;
    let slug = gerar_slug(&nome, &slugs);
    garantir_pastas(raiz, &slug)?;
    config.perfis.insert(slug.clone(), Aparencia { nome, ..nova });
    salvar(raiz, config)?;
    Ok(slug)
}

fn pasta_dados(raiz: &Path, slug: &str) -> PathBuf {
    raiz.join(slug).join("codex")
}

fn pasta_perfil(raiz: &Path, slug: &str) -> PathBuf {
    raiz.join(slug).join("perfil")
}

fn garantir_pastas(raiz: &Path, slug: &str) -> Result<(), Erro> {
    fs::create_dir_all(pasta_dados(raiz, slug)).map_err(erro_io)?;
    fs::create_dir_all(pasta_perfil(raiz, slug)).map_err(erro_io)
}

/// Só aceita uma pasta real que seja filha direta da raiz.
fn alvo_exclusao(raiz: &Path, slug: &str) -> Result<PathBuf, Erro> {
    const PONTO_DE_REANALISE: u32 = 0x400;
    let alvo = raiz.join(slug);
    let real = slug_valido(slug)
        && fs::symlink_metadata(&alvo)
            .is_ok_and(|m| m.is_dir() && m.file_attributes() & PONTO_DE_REANALISE == 0);
    if real {
        Ok(alvo)
    } else {
        Err(erro("A pasta do perfil não foi encontrada.", "The profile folder was not found."))
    }
}

/// Move a pasta do perfil para a Lixeira.
pub fn excluir(raiz: &Path, slug: &str) -> Result<(), Erro> {
    let alvo = alvo_exclusao(raiz, slug)?;
    if localizar(raiz, &Some(slug.into())).is_some() {
        return Err(erro("Pare o perfil antes de excluí-lo.", "Stop the profile before deleting it."));
    }
    // FO_DELETE exige a lista terminada por dois nulos.
    let origem = HSTRING::from(format!("{}\0", alvo.display()));
    let mut operacao = SHFILEOPSTRUCTW {
        wFunc: 3, // FO_DELETE
        pFrom: PCWSTR(origem.as_ptr()),
        // ALLOWUNDO | NOCONFIRMATION | WANTNUKEWARNING: vai para a Lixeira e o
        // Windows ainda pergunta se a exclusão tiver de ser definitiva.
        fFlags: 0x40 | 0x10 | 0x4000,
        ..Default::default()
    };
    let codigo = unsafe { SHFileOperationW(&mut operacao) };
    if codigo != 0 || operacao.fAnyOperationsAborted.as_bool() || alvo.exists() {
        return Err(erro(
            format!("Não foi possível mover o perfil para a Lixeira (código {codigo})."),
            format!("Could not move the profile to the Recycle Bin (code {codigo})."),
        ));
    }
    Ok(())
}

// ------------------------------------------------------------------ aplicativo

#[derive(Clone, PartialEq, Debug)]
pub struct Aplicativo {
    pub exe: PathBuf,
    pub versao: String,
}

/// Localiza o ChatGPT da Microsoft Store. O caminho muda a cada atualização.
pub fn aplicativo() -> Option<Aplicativo> {
    let familia = HSTRING::from(FAMILIA);
    let (mut quantos, mut tamanho) = (0u32, 0u32);
    unsafe {
        let _ = GetPackagesByPackageFamily(&familia, &mut quantos, None, &mut tamanho, None);
        if quantos == 0 {
            return None;
        }
        let mut nomes = vec![PWSTR::null(); quantos as usize];
        let mut buffer = vec![0u16; tamanho as usize];
        let r = GetPackagesByPackageFamily(
            &familia,
            &mut quantos,
            Some(nomes.as_mut_ptr()),
            &mut tamanho,
            Some(PWSTR(buffer.as_mut_ptr())),
        );
        if r.0 != 0 {
            return None;
        }
        let completo = nomes.first()?.to_string().ok()?;
        let nome = HSTRING::from(&completo);
        let mut n = 0u32;
        let _ = GetPackagePathByFullName(&nome, &mut n, None);
        let mut caminho = vec![0u16; n as usize];
        if GetPackagePathByFullName(&nome, &mut n, Some(PWSTR(caminho.as_mut_ptr()))).0 != 0 {
            return None;
        }
        let fim = caminho.iter().position(|c| *c == 0).unwrap_or(caminho.len());
        let exe = PathBuf::from(OsString::from_wide(&caminho[..fim])).join(r"app\ChatGPT.exe");
        exe.is_file().then(|| Aplicativo {
            exe,
            versao: completo.split('_').nth(1).unwrap_or("?").to_string(),
        })
    }
}

// ------------------------------------------------------------------- processos

#[derive(Clone, PartialEq, Debug)]
pub struct Instancia {
    pub chave: Chave,
    pub pid: u32,
    /// Segundos desde 1970.
    pub inicio: u64,
    /// Memória somada do processo e dos descendentes, em MB.
    pub memoria_mb: u64,
}

fn processos() -> System {
    let mut s = System::new().expect("lista de processos indisponível");
    let tipo = ProcessRefreshKind::nothing()
        .with_memory()
        .with_cmd(UpdateKind::Always)
        .with_exe(UpdateKind::Always);
    s.refresh_processes_specifics(ProcessesToUpdate::All, true, tipo);
    s
}

fn igual(a: &str, b: &Path) -> bool {
    let normal = |s: &str| s.replace('/', "\\").trim_end_matches('\\').to_lowercase();
    normal(a) == normal(&b.to_string_lossy())
}

/// Diz a qual perfil pertence um processo principal do ChatGPT.
/// `None` externo: processo auxiliar, ilegível ou de um perfil desconhecido.
fn classificar(args: &[String], raiz: &Path, slugs: &[String]) -> Option<Chave> {
    if args.is_empty() || args.iter().any(|a| a.starts_with("--type=")) {
        return None;
    }
    match args.iter().find_map(|a| a.strip_prefix("--user-data-dir=")) {
        None => Some(None),
        Some(dir) => slugs
            .iter()
            .find(|s| igual(dir.trim_matches('"'), &pasta_perfil(raiz, s)))
            .map(|s| Some(s.clone())),
    }
}

/// O processo e todos os descendentes, com a hora de início de cada um.
fn arvore(s: &System, pid: Pid) -> Vec<(Pid, u64)> {
    let Some(p) = s.process(pid) else { return vec![] };
    let mut lista = vec![(pid, p.start_time())];
    let mut vistos = HashSet::from([pid]);
    let mut i = 0;
    while i < lista.len() {
        let (pai, inicio) = lista[i];
        for (id, filho) in s.processes() {
            // Um "filho" mais antigo que o pai indica PID reutilizado.
            if filho.parent() == Some(pai) && filho.start_time() >= inicio && vistos.insert(*id) {
                lista.push((*id, filho.start_time()));
            }
        }
        i += 1;
    }
    lista
}

pub fn varrer(raiz: &Path, slugs: &[String]) -> Vec<Instancia> {
    let s = processos();
    let mut achados: Vec<Instancia> = s
        .processes()
        .iter()
        .filter(|(_, p)| {
            p.name().eq_ignore_ascii_case("ChatGPT.exe")
                && p.exe().is_some_and(|e| {
                    e.to_string_lossy().to_lowercase().contains(r"\windowsapps\openai.codex_")
                })
        })
        .filter_map(|(pid, p)| {
            let args: Vec<String> =
                p.cmd().iter().map(|a| a.to_string_lossy().into_owned()).collect();
            let chave = classificar(&args, raiz, slugs)?;
            Some(Instancia { chave, pid: pid.as_u32(), inicio: p.start_time(), memoria_mb: 0 })
        })
        .collect();
    // Uma segunda chamada cria um processo passageiro: vale o mais antigo.
    achados.sort_by(|a, b| (&a.chave, a.inicio, a.pid).cmp(&(&b.chave, b.inicio, b.pid)));
    achados.dedup_by(|b, a| a.chave == b.chave);
    for i in &mut achados {
        let bytes: u64 = arvore(&s, Pid::from_u32(i.pid))
            .iter()
            .filter_map(|(id, _)| s.process(*id))
            .map(|p| p.memory())
            .sum();
        i.memoria_mb = bytes / (1024 * 1024);
    }
    achados
}

fn localizar(raiz: &Path, chave: &Chave) -> Option<Instancia> {
    let slugs: Vec<String> = chave.iter().cloned().collect();
    varrer(raiz, &slugs).into_iter().find(|i| &i.chave == chave)
}

fn iniciar(raiz: &Path, chave: &Chave) -> Result<(), Erro> {
    let app = aplicativo().ok_or_else(|| {
        erro(
            "O ChatGPT da Microsoft Store não está instalado.",
            "ChatGPT from the Microsoft Store is not installed.",
        )
    })?;
    let mut comando = match chave {
        // Mesma ativação do menu Iniciar.
        None => {
            let mut c = Command::new("explorer.exe");
            c.arg(format!(r"shell:AppsFolder\{FAMILIA}!App"));
            c.env_remove(VAR_DADOS).env_remove(VAR_PERFIL);
            c
        }
        Some(slug) => {
            garantir_pastas(raiz, slug)?;
            let perfil = pasta_perfil(raiz, slug);
            let mut c = Command::new(&app.exe);
            c.arg(format!("--user-data-dir={}", perfil.display()));
            c.env(VAR_DADOS, pasta_dados(raiz, slug)).env(VAR_PERFIL, perfil);
            c
        }
    };
    if let Some(casa) = std::env::var_os("USERPROFILE") {
        comando.current_dir(casa);
    }
    comando
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| {
            erro(format!("Não foi possível abrir o ChatGPT: {e}"), format!("Could not open ChatGPT: {e}"))
        })
}

fn aguardar(limite: Duration, mut pronto: impl FnMut() -> bool) -> bool {
    let fim = Instant::now() + limite;
    loop {
        if pronto() {
            return true;
        }
        if Instant::now() >= fim {
            return false;
        }
        thread::sleep(Duration::from_millis(250));
    }
}

/// Abre o perfil ou, se já estiver aberto, traz a janela dele à frente.
pub fn abrir(raiz: &Path, chave: &Chave) -> Result<(), Erro> {
    if let Some(i) = localizar(raiz, chave) {
        if let Some(janela) = janela_principal(i.pid) {
            trazer(janela);
            return Ok(());
        }
        // Só na bandeja: uma nova chamada pede à instância que reabra a janela.
        iniciar(raiz, chave)?;
        let mut janela = None;
        aguardar(Duration::from_secs(8), || {
            janela = janela_principal(i.pid);
            janela.is_some()
        });
        janela.map(trazer).ok_or_else(|| {
            erro("O ChatGPT está aberto, mas sem janela visível.", "ChatGPT is running without a visible window.")
        })
    } else {
        iniciar(raiz, chave)?;
        if aguardar(Duration::from_secs(12), || localizar(raiz, chave).is_some()) {
            Ok(())
        } else {
            Err(erro("O ChatGPT não iniciou.", "ChatGPT did not start."))
        }
    }
}

fn encerrar(pid: u32) {
    unsafe {
        if let Ok(h) = OpenProcess(PROCESS_TERMINATE, false, pid) {
            let _ = TerminateProcess(h, 1);
            let _ = CloseHandle(h);
        }
    }
}

/// Pede o fechamento da janela e, se preciso, encerra a árvore do perfil.
pub fn parar(raiz: &Path, chave: &Chave) -> Result<(), Erro> {
    let Some(i) = localizar(raiz, chave) else { return Ok(()) };
    let lista = arvore(&processos(), Pid::from_u32(i.pid));
    for janela in janelas(i.pid) {
        unsafe {
            let _ = PostMessageW(Some(janela), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
    // O X só esconde o ChatGPT na bandeja; a espera deixa a página salvar o estado.
    aguardar(Duration::from_millis(1500), || localizar(raiz, chave).is_none());
    let s = processos();
    for (pid, inicio) in lista {
        // Confere a hora de início para nunca atingir um PID reutilizado.
        if s.process(pid).is_some_and(|p| p.start_time() == inicio) {
            encerrar(pid.as_u32());
        }
    }
    if aguardar(Duration::from_secs(5), || localizar(raiz, chave).is_none()) {
        Ok(())
    } else {
        Err(erro("Não foi possível parar o perfil.", "Could not stop the profile."))
    }
}

// --------------------------------------------------------------------- janelas

/// Janelas de aplicativo visíveis (ou minimizadas) do processo.
pub fn janelas(pid: u32) -> Vec<HWND> {
    struct Busca(u32, Vec<HWND>);
    unsafe extern "system" fn visitar(h: HWND, l: LPARAM) -> BOOL {
        unsafe {
            let busca = &mut *(l.0 as *mut Busca);
            let mut dono = 0;
            GetWindowThreadProcessId(h, Some(&mut dono));
            let estilo = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
            if dono == busca.0
                && IsWindowVisible(h).as_bool()
                && GetWindow(h, GW_OWNER).is_err()
                && estilo & WS_EX_TOOLWINDOW.0 == 0
                && GetWindowTextLengthW(h) > 0
            {
                busca.1.push(h);
            }
        }
        true.into()
    }
    let mut busca = Busca(pid, vec![]);
    unsafe {
        let _ = EnumWindows(Some(visitar), LPARAM(&mut busca as *mut Busca as isize));
    }
    busca.1
}

fn janela_principal(pid: u32) -> Option<HWND> {
    janelas(pid).into_iter().max_by_key(|h| {
        let mut p = WINDOWPLACEMENT {
            length: size_of::<WINDOWPLACEMENT>() as u32,
            ..Default::default()
        };
        let _ = unsafe { GetWindowPlacement(*h, &mut p) };
        let RECT { left, top, right, bottom } = p.rcNormalPosition;
        (right - left) as i64 * (bottom - top) as i64
    })
}

fn trazer(h: HWND) {
    unsafe {
        if IsIconic(h).as_bool() {
            let _ = ShowWindow(h, SW_RESTORE);
        }
        let _ = SetForegroundWindow(h);
    }
}

/// Se o gerenciador já estiver aberto, mostra a janela dele.
pub fn ativar_janela(titulo: &str) -> bool {
    match unsafe { FindWindowW(PCWSTR::null(), &HSTRING::from(titulo)) } {
        Ok(h) => {
            trazer(h);
            true
        }
        Err(_) => false,
    }
}

pub fn mostrar_erro_fatal(texto: &str) {
    unsafe {
        MessageBoxW(None, &HSTRING::from(texto), &HSTRING::from("Gerenciador do ChatGPT"), MB_ICONERROR);
    }
}

pub fn abrir_pasta(pasta: &Path) {
    let _ = Command::new("explorer.exe").arg(pasta).spawn();
}

// ---------------------------------------------------------------------- testes

#[cfg(test)]
mod testes {
    use super::*;

    fn temp(nome: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("gerenciador-{nome}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    fn nova(nome: &str) -> Aparencia {
        Aparencia { nome: nome.into(), ..Default::default() }
    }

    #[test]
    fn borda_padrao_distingue_a_conta_principal() {
        let c: Config =
            serde_json::from_str(r#"{"perfis":{"ti":{"nome":"TI","icone":3}}}"#).unwrap();
        let a = c.aparencia(&Some("ti".into()));
        assert_eq!((a.nome.as_str(), a.icone, a.espessura), ("TI", 3, 4));
        let principal = c.aparencia(&None);
        assert_eq!(principal.espessura, 4);
        assert_ne!(principal.cor, a.cor);
    }

    #[test]
    fn slug() {
        assert_eq!(gerar_slug("Área Técnica", &[]), "area-tecnica");
        assert_eq!(gerar_slug("  Operação & Ação ", &[]), "operacao-acao");
        assert_eq!(gerar_slug("Trabalho", &["TRABALHO".into(), "trabalho-2".into()]), "trabalho-3");
        for nome in ["CON", "com1", "日本", "..\\..", "-", "a/b"] {
            let s = gerar_slug(nome, &[]);
            assert!(slug_valido(&s), "{nome} -> {s}");
            assert_ne!(s, nome.to_lowercase());
        }
    }

    #[test]
    fn classificacao() {
        let raiz = Path::new(r"C:\Users\x\.chatgpt-contas");
        let slugs = ["ti".to_string(), "ti-2".to_string()];
        let c = |a: &[&str]| {
            classificar(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>(), raiz, &slugs)
        };
        assert_eq!(c(&["ChatGPT.exe"]), Some(None));
        assert_eq!(c(&[]), None);
        assert_eq!(c(&["ChatGPT.exe", "--type=renderer"]), None);
        let arg = r"--user-data-dir=c:\users\X\.chatgpt-contas\TI-2\perfil\";
        assert_eq!(c(&["ChatGPT.exe", arg]), Some(Some("ti-2".into())));
        // Perfil alheio nunca pode ser confundido com a conta principal.
        assert_eq!(c(&["ChatGPT.exe", r"--user-data-dir=C:\outro"]), None);
    }

    #[test]
    fn exclusao_so_aceita_filho_direto() {
        let raiz = temp("exclusao");
        fs::create_dir_all(raiz.join("ok")).unwrap();
        assert_eq!(alvo_exclusao(&raiz, "ok").unwrap(), raiz.join("ok"));
        for ruim in ["", ".", "..", r"..\x", r"ok\..", "C:", "inexistente"] {
            assert!(alvo_exclusao(&raiz, ruim).is_err(), "{ruim}");
        }
        fs::remove_dir_all(raiz).unwrap();
    }

    #[test]
    fn criar_e_recarregar() {
        let raiz = temp("criar");
        fs::create_dir_all(raiz.join("do-script")).unwrap();
        let mut c = carregar(&raiz);
        assert_eq!(criar(&raiz, &mut c, nova(" Área Técnica ")).unwrap(), "area-tecnica");
        assert!(criar(&raiz, &mut c, nova("área técnica")).is_err());
        assert!(criar(&raiz, &mut c, nova("chatgpt")).is_err());
        assert!(criar(&raiz, &mut c, nova("  ")).is_err());
        assert_eq!(carregar(&raiz), c);
        assert_eq!(listar(&raiz), ["area-tecnica", "do-script"]);
        assert_eq!(c.aparencia(&Some("do-script".into())).nome, "do-script");
        fs::write(raiz.join(ARQUIVO), "{quebrado").unwrap();
        assert_eq!(carregar(&raiz), Config::default());
        assert!(raiz.join("gerenciador.json.invalido").exists());
        fs::remove_dir_all(raiz).unwrap();
    }

    /// `cargo test tempo_varredura -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn tempo_varredura() {
        for _ in 0..4 {
            let t = Instant::now();
            let n = varrer(Path::new("x"), &[]).len();
            println!("{n} em {:?}", t.elapsed());
        }
    }

    /// Abre o ChatGPT de verdade em uma raiz temporária:
    /// `cargo test ciclo_real -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn ciclo_real() {
        let raiz = temp("ciclo real");
        let principal = localizar(&raiz, &None).map(|i| i.pid);
        let mut c = Config::default();
        let chave = Some(criar(&raiz, &mut c, nova("Teste Ação")).unwrap());
        abrir(&raiz, &chave).unwrap();
        let i = localizar(&raiz, &chave).unwrap();
        assert!(aguardar(Duration::from_secs(20), || janela_principal(i.pid).is_some()));
        println!("aberto: {i:?}");

        let h = janela_principal(i.pid).unwrap();
        let _ = unsafe { ShowWindow(h, SW_MINIMIZE) };
        assert!(aguardar(Duration::from_secs(5), || unsafe { IsIconic(h) }.as_bool()));
        abrir(&raiz, &chave).unwrap();
        assert!(!unsafe { IsIconic(h) }.as_bool());
        println!("minimizar e trazer: ok");

        unsafe { PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0)).unwrap() };
        thread::sleep(Duration::from_secs(3));
        println!(
            "apos fechar no X: vivo={} janela={}",
            localizar(&raiz, &chave).is_some(),
            janela_principal(i.pid).is_some()
        );
        abrir(&raiz, &chave).unwrap();
        let i = localizar(&raiz, &chave).unwrap();
        assert!(aguardar(Duration::from_secs(20), || janela_principal(i.pid).is_some()));
        println!("reabrir: ok");

        assert!(excluir(&raiz, chave.as_ref().unwrap()).is_err());
        let t = Instant::now();
        parar(&raiz, &chave).unwrap();
        println!("parar: ok em {:?}", t.elapsed());
        excluir(&raiz, chave.as_ref().unwrap()).unwrap();
        assert!(listar(&raiz).is_empty());
        println!("excluir: ok");
        assert_eq!(localizar(&raiz, &None).map(|i| i.pid), principal);
        fs::remove_dir_all(raiz).unwrap();
    }
}
