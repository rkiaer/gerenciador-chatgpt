# Handoff - Gerenciador do ChatGPT

Atualizado em 2026-12-24. Registro de auditoria: [AUD-2026-12-24-1310](docs/auditoria/AUD-2026-12-24-1310/AUDITORIA.md).

## Estado atual

- Versão publicada: 0.2.1, commit `ead2488`, branch `main`.
- Repositório: https://github.com/rkiaer/gerenciador-chatgpt (público, licença MIT).
- O executável publicado não tem assinatura digital.

## Itens concluídos

- Script `abrir-chatgpt.ps1`.
- Aplicativo em Rust: criar, abrir, trazer à frente, editar, parar e excluir perfis.
- Borda por perfil, com cor e espessura. Todos os perfis têm borda por padrão.
- README, capturas de tela, licença e duas versões publicadas.

## Itens em andamento

- Assinatura digital: a pesquisa terminou. A recomendação é o Certum Open Source na nuvem, em nome do autor.

## Pendências

1. Escolher e obter o certificado. Só o usuário pode comprar e validar a identidade.
2. Criar um script de publicação ou uma GitHub Action, com `--remap-path-prefix`.
3. Avaliar a criação de `rust-toolchain.toml`.
4. Repetir o teste manual `ciclo_real`.
5. Testar vários monitores, escala diferente de 100% e Windows 10.
6. Confirmar o login com uma segunda conta.
7. Atualizar para a 0.2.1 a cópia que o usuário executa fora do projeto.

## Decisões

- O nome da empresa do autor não aparece no aplicativo público.
- A conta principal nasce com borda azul. Os perfis novos nascem com borda verde.
- As justificativas técnicas estão em [sdd.md](sdd.md).

## Riscos

- O aplicativo usa ajustes não documentados do ChatGPT. Uma atualização pode exigir correção.
- Uma compilação sem `--remap-path-prefix` grava o nome do usuário no executável.
- A assinatura digital não elimina o aviso do SmartScreen de imediato.

## Último ponto validado

Em 2026-12-24, no commit `ead2488`: 6 testes passaram, o clippy não gerou avisos e a compilação terminou. O hash do executável publicado é igual ao local.

## Próximo passo

Decidir o caminho da assinatura digital: Certum (pago) ou SignPath Foundation (grátis, com exigências).

## Execução em outra máquina

Situação: `Preparado, não validado em outra máquina`.

### Pré-requisitos e versões

| Item | Versão usada | Para quê |
|---|---|---|
| Windows 11 | 10.0.26300 | Sistema. O Windows 10 não foi testado |
| ChatGPT da Microsoft Store | 26.1218.6710.0 | Aplicativo gerenciado |
| Rust, alvo `x86_64-pc-windows-msvc` | 1.99.1 | Compilar |
| Visual Studio com as ferramentas de C++ | 18.13 | Ligar o executável |
| Git | 2.55.0 | Obter o código |
| GitHub CLI | 2.102.1 | Só para publicar |

As bibliotecas têm versão fixa em `gerenciador/Cargo.lock`. Use sempre `--locked`.

### Permissões

- O aplicativo não exige administrador.
- O script exige uma política de execução que aceite scripts locais, como `RemoteSigned`.
- A publicação exige acesso de escrita ao repositório.

### Variáveis de ambiente

Nenhuma é obrigatória. Os nomes estão em [.env.example](.env.example).

### Instalação

1. Instale os pré-requisitos.
2. Obtenha o código:

   ```powershell
   git clone https://github.com/rkiaer/gerenciador-chatgpt.git
   ```

3. Entre na pasta do aplicativo:

   ```powershell
   cd gerenciador-chatgpt\gerenciador
   ```

### Teste

```powershell
cargo test --locked
```

Resultado esperado: 6 testes passam e 2 são ignorados. A primeira execução compila as bibliotecas e pode levar mais de 5 minutos.

Os 2 testes ignorados são manuais. O teste `ciclo_real` abre o ChatGPT de verdade.

### Execução

```powershell
cargo run --release --locked
```

### Verificação do ambiente

1. Confirme o Rust: `rustc -V`
2. Confirme o ChatGPT: `Get-AppxPackage OpenAI.Codex`
3. Execute os testes.
4. Abra o aplicativo e confirme que a conta principal aparece na lista.

### Dados dos perfis

Atenção: a pasta `%USERPROFILE%\.chatgpt-contas` contém os logins das contas. Não copie essa pasta para outra máquina e não a sincronize.

Crie os perfis de novo na outra máquina e faça o login em cada um.

### Problemas conhecidos

| Sintoma | Causa | Ação |
|---|---|---|
| A janela continua na bandeja depois do X | Comportamento do ChatGPT | Use **Parar** no gerenciador |
| O SmartScreen exibe um aviso | O executável não tem assinatura | Compile a partir do código ou confirme a execução |
| Não é possível substituir o executável | O processo da borda está aberto | Feche os ChatGPTs e espere cerca de 10 segundos |
| A borda não muda depois de atualizar o aplicativo | O processo antigo da borda continua ativo | Feche os ChatGPTs, espere e abra o aplicativo novo |

## Publicação de uma versão

Atenção: compile sempre com `--remap-path-prefix`. Sem essa opção, o executável público contém o nome do usuário.

1. Atualize `version` em `gerenciador/Cargo.toml`.
2. Entre na pasta `gerenciador`.
3. Defina a opção de compilação:

   ```powershell
   $env:RUSTFLAGS = "--remap-path-prefix=$HOME=~"
   ```

4. Execute `cargo test`. Este comando também atualiza o `Cargo.lock`.
5. Execute `cargo build --release --locked`.
6. No PowerShell 7, confirme que o nome do usuário não está no executável. O resultado deve ser `False`:

   ```powershell
   [Text.Encoding]::Latin1.GetString([IO.File]::ReadAllBytes("target\release\gerenciador-chatgpt.exe")).Contains($env:USERNAME)
   ```

7. Peça a aprovação do usuário para o commit, a tag e o envio.
8. Crie a versão com `gh release create` e inclua o SHA-256 nas notas.
9. Compare o hash do arquivo publicado com o hash local.
