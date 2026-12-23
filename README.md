# Gerenciador do ChatGPT

Abra várias janelas do ChatGPT Desktop no Windows, cada uma com a sua conta.

![Lista de perfis do gerenciador](docs/perfis.png)

Cada perfil usa o mesmo ChatGPT instalado pela Microsoft Store, mas com uma pasta
própria para login, cookies e conversas locais do Codex. A instalação normal
continua como está e aparece como conta principal.

> Projeto independente, sem vínculo com a OpenAI. Usa ajustes do aplicativo que não
> são documentados, então uma atualização do ChatGPT pode exigir correções aqui.

## Recursos

- Criar, abrir, trazer à frente, parar e excluir perfis (a exclusão vai para a Lixeira).
- Nome, ícone e borda colorida por perfil, para saber de qual conta é cada janela.
- Cor da borda livre e espessura de 0 a 12 px. A borda continua ativa com o gerenciador fechado.
- Lista de sessões com PID, tempo aberto e memória.
- Interface em português e inglês.

![Edição de nome, ícone, cor e espessura da borda](docs/editar-perfil.png)

## Instalação

1. Instale o ChatGPT pela Microsoft Store.
2. Baixe `gerenciador-chatgpt.exe` na [versão mais recente](https://github.com/rkiaer/gerenciador-chatgpt/releases/latest) e execute. Não há instalador.

O executável não tem assinatura digital, e por isso o SmartScreen pode exibir um aviso.
Se preferir, compile a partir do código.

## Como usar

1. Em **Novo perfil**, escolha nome, ícone e borda.
2. Clique em **Abrir** e entre com a outra conta. Faça um login por vez.
3. Para encerrar, use **Parar**: fechar a janela no X deixa o ChatGPT na bandeja.

Os perfis ficam em `%USERPROFILE%\.chatgpt-contas`. Essa pasta contém os logins das
contas: não a compartilhe nem sincronize.

Respeite os termos de uso da OpenAI. Este projeto serve para separar contas, como a
pessoal e a de trabalho, e não para contornar limites.

### Sem interface

O script [`abrir-chatgpt.ps1`](abrir-chatgpt.ps1) abre um perfil pelo PowerShell, usando
as mesmas pastas (sem a borda, se o gerenciador não tiver sido aberto):

```powershell
.\abrir-chatgpt.ps1 trabalho
```

## Compilar

Requer Windows, [Rust](https://rustup.rs) e as ferramentas de C++ do Visual Studio.

```powershell
cd gerenciador
cargo test
cargo build --release
```

O executável fica em `gerenciador\target\release\gerenciador-chatgpt.exe`.

## Como funciona

O ChatGPT é aberto com `CODEX_HOME`, `CODEX_ELECTRON_USER_DATA_PATH` e
`--user-data-dir` apontando para as pastas do perfil. A borda é desenhada por um
processo auxiliar do próprio executável, que acompanha as janelas e termina sozinho
quando não há mais perfis com borda abertos. Nada é injetado no ChatGPT.

| Arquivo | Papel |
|---|---|
| `gerenciador/src/nucleo.rs` | Perfis, processos e janelas |
| `gerenciador/src/borda.rs` | Borda colorida |
| `gerenciador/src/main.rs` | Interface |
| `gerenciador/src/estilo.rs` | Cores, fontes e componentes |

## Inspiração

Este projeto foi inspirado no
[chatgpt-multi-account](https://github.com/ccheney/chatgpt-multi-account), de ccheney,
que faz o mesmo no macOS com um script Bash. O código daqui foi escrito do zero para o
Windows.

## Licença

Código sob a licença [MIT](LICENSE). A fonte [Geist](https://github.com/vercel/geist-font) é distribuída sob a
[SIL Open Font License 1.1](gerenciador/assets/OFL.txt).
