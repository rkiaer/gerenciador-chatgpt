# AUD-2026-12-24-1310 - Criação e publicação do Gerenciador do ChatGPT

## 1. Identificação e estado

| Campo | Valor |
|---|---|
| Código do documento | AUD-2026-12-24-1310 |
| Edição | 001 |
| Data e hora de início e de término (com fuso) | Início: 2026-12-22 18:24 (UTC-3). Término: 2026-12-24 13:25 (UTC-3) |
| Projeto | Gerenciador do ChatGPT (`gerenciador-chatgpt`), versão 0.2.1 |
| Objetivo e escopo da sessão | Abrir várias contas do ChatGPT Desktop no Windows, com um aplicativo próprio, e publicar o projeto |
| Repositório e branch | https://github.com/rkiaer/gerenciador-chatgpt (público), branch `main` |
| Commit inicial / commit final | Inicial: não havia repositório. Primeiro commit: `2c09a98`. Final: `ead2488` |
| Máquina, sistema operacional e versões das ferramentas | Windows 11, versão 10.0.26300. Rust e Cargo 1.99.1 (MSVC), Visual Studio Build 18.13, Git 2.55.0, GitHub CLI 2.102.1, PowerShell 7.6.11, ChatGPT Desktop 26.1218.6710.0 (EV-26) |
| Estado inicial do projeto | Pasta sem código e sem Git |
| Executor | Claude Code (Claude Opus 5.6) sob comando de Raul Kiaer |
| Documentos relacionados | `handoff.md`, `sdd.md`, `memory.md`, `PROMPT_CONTINUIDADE.md` |
| Limites do histórico | O contexto da sessão foi compactado uma vez. As evidências vieram do registro completo da sessão. As evidências longas foram cortadas, com marcação no texto |

Declaração: este documento usa princípios adaptados da ASD-STE100 e da S1000D. Ele não declara conformidade formal com essas especificações.

Regras deste registro:

- O repositório é público. As evidências ocultam o usuário, o e-mail, a empresa e os caminhos pessoais.
- `<PROJETO>`, `<TEMP>` e `<USUARIO>` substituem os valores ocultos.
- Os horários da tabela de operações usam UTC-3. Os horários das evidências usam UTC.

## 2. Resumo

A sessão criou um script e um aplicativo em Rust que abrem o ChatGPT Desktop com várias contas. Cada conta usa uma pasta própria, e cada janela recebe uma borda colorida. O projeto está publicado no GitHub com licença MIT, na versão 0.2.1. Os testes automáticos passaram na verificação final. O executável não tem assinatura digital, e a escolha do certificado está pendente.

## 3. O que foi feito (módulo de descrição)

| ID | Data/Hora | Operação | Objetivo | Arquivos criados, alterados ou removidos | Resultado |
|---|---|---|---|---|---|
| OP-01 | 22/12 18:24 | Análise do projeto de referência | Entender o `chatgpt-multi-account` | Nenhum no projeto | Concluído |
| OP-02 | 22/12 18:26 | Verificação no Windows | Confirmar se uma segunda instância isolada funciona | Nenhum no projeto | Concluído |
| OP-03 | 22/12 18:40 | Criação do script | Abrir uma conta por nome | `abrir-chatgpt.ps1` | Concluído |
| OP-04 | 22/12 18:53 | Núcleo do aplicativo | Gerir perfis, processos e janelas | `gerenciador/` (`Cargo.toml`, `src/nucleo.rs`, `assets/`) | Concluído |
| OP-05 | 22/12 19:06 | Interface do aplicativo | Reproduzir o layout pedido | `src/main.rs`, `src/estilo.rs`, `build.rs` | Concluído |
| OP-06 | 22/12 19:09 | Testes pela interface | Validar o ciclo de um perfil | `src/main.rs`, `src/estilo.rs`, `gerenciador-chatgpt.exe` | Concluído |
| OP-07 | 23/12 15:35 | Borda pelo recurso do Windows 11 | Colorir a janela do ChatGPT | `src/nucleo.rs` (código depois substituído) | Abandonado |
| OP-08 | 23/12 15:38 | Borda com cor e espessura | Desenhar a borda em um processo auxiliar | `src/borda.rs`, `src/nucleo.rs`, `src/main.rs`, `src/estilo.rs` | Concluído |
| OP-09 | 23/12 15:47 | Preparação para publicar | Remover dados internos e criar as capturas | `docs/perfis.png`, `docs/editar-perfil.png`, `README.md`, `assets/OFL.txt`, `.gitignore` | Concluído |
| OP-10 | 23/12 15:53 | Publicação da versão 0.2.0 | Criar o repositório público | Commit `2c09a98`, tag `v0.2.0` | Concluído |
| OP-11 | 23/12 15:55 | Licença | Aplicar a licença MIT | `LICENSE`, `README.md`, `Cargo.toml`; commit `e807a74` | Concluído |
| OP-12 | 23/12 16:11 | Pesquisa de assinatura digital | Escolher um certificado | Nenhum | Concluído |
| OP-13 | 23/12 16:14 | Correção da borda padrão | Dar borda à conta principal | `src/nucleo.rs`, `Cargo.toml`, `Cargo.lock` | Concluído |
| OP-14 | 23/12 16:17 | Publicação da versão 0.2.1 | Publicar a correção | Commit `ead2488`, tag `v0.2.1` | Concluído |
| OP-15 | 23/12 16:20 | Trabalho em documento de outro projeto | O usuário enviou o documento por engano | Nenhum neste projeto. Um arquivo foi criado na pasta do outro projeto e depois apagado | Revertido |
| OP-16 | 23/12 16:40 | Consulta de câmbio e cupons | Estimar o custo do certificado | Nenhum | Concluído |
| OP-17 | 24/12 13:10 | Auditoria e fechamento | Registrar a sessão | `docs/auditoria/`, `handoff.md`, `sdd.md`, `memory.md`, `PROMPT_CONTINUIDADE.md`, `.env.example` | Concluído |

O usuário também fez três perguntas respondidas sem operação. Elas trataram da Microsoft Store, do número de perfis e do assunto de um e-mail.

Decisões técnicas e justificativas:

- Usar uma pasta por perfil, com `CODEX_HOME`, `CODEX_ELECTRON_USER_DATA_PATH` e `--user-data-dir` - o teste mostrou isolamento completo - OP-02.
- Localizar o ChatGPT pela família do pacote - a pasta do pacote muda a cada atualização - OP-03 e OP-04.
- Encerrar processos com `TerminateProcess` - o encerramento da biblioteca `sysinfo` foi lento - OP-05.
- Desenhar a borda em uma janela própria - o recurso do Windows 11 não oferece espessura - OP-08.
- Colocar a borda acima da janela do ChatGPT - a sombra do ChatGPT escurecia a borda colocada atrás - OP-08.
- Usar um processo auxiliar para a borda - a borda continua depois que o gerenciador fecha - OP-08.
- Mover o perfil excluído para a Lixeira - o usuário pode recuperar os dados - OP-04.
- Retirar o nome da empresa do aplicativo público - o repositório é público - OP-09.
- Compilar as versões com `--remap-path-prefix` - o executável não expõe o nome do usuário - OP-09.
- Dar borda padrão também à conta principal - pedido do usuário - OP-13.

## 4. Como foi feito (módulo de procedimento)

Os comandos exatos estão nas evidências citadas em cada bloco. Os comandos curtos também estão abaixo.

### OP-01 - Análise do projeto de referência
- Ferramentas usadas: Git, Bash.
- Comandos exatos, na ordem de execução: EV-01.
- Parâmetros e configurações: cópia em pasta temporária.
- Resultado intermediário e resultado final: o projeto é um script Bash para macOS e não roda no Windows.
- Como reproduzir: clone `https://github.com/ccheney/chatgpt-multi-account` e leia o script.
- Evidência: EV-01

### OP-02 - Verificação no Windows
- Ferramentas usadas: PowerShell, Bash.
- Comandos exatos, na ordem de execução: EV-02 e EV-03.
- Parâmetros e configurações: pastas temporárias para dados e perfil.
- Resultado intermediário e resultado final: a segunda instância abriu isolada, e a original continuou aberta.
- Como reproduzir: execute `.\abrir-chatgpt.ps1 teste`.
- Evidência: EV-02, EV-03

### OP-03 - Criação do script
- Ferramentas usadas: PowerShell 5.1 e 7.
- Comandos exatos, na ordem de execução: EV-04.
- Parâmetros e configurações: o nome da conta aceita letras, números, hífen e sublinhado.
- Resultado intermediário e resultado final: o script funcionou nas duas versões do PowerShell.
- Como reproduzir: `.\abrir-chatgpt.ps1 trabalho`
- Evidência: EV-04

### OP-04 - Núcleo do aplicativo
- Ferramentas usadas: Rust, Cargo.
- Comandos exatos, na ordem de execução: EV-05, EV-06 e EV-07.
- Parâmetros e configurações: eframe 0.38, sysinfo 0.40, windows 0.101.
- Resultado intermediário e resultado final: a primeira compilação falhou (ERR-01). O ciclo real passou na segunda execução.
- Como reproduzir: `cd gerenciador` e `cargo test --locked`
- Evidência: EV-05, EV-06, EV-07

### OP-05 - Interface do aplicativo
- Ferramentas usadas: Rust, eframe/egui, clippy.
- Comandos exatos, na ordem de execução: EV-08.
- Parâmetros e configurações: janela de 620 x 540 pontos, mínimo de 560 x 420.
- Resultado intermediário e resultado final: a primeira compilação falhou (ERR-04). A segunda gerou o executável.
- Como reproduzir: `cargo build --release --locked`
- Evidência: EV-08

### OP-06 - Testes pela interface
- Ferramentas usadas: PowerShell com UI Automation.
- Comandos exatos, na ordem de execução: EV-09, EV-10 e EV-11.
- Parâmetros e configurações: perfil descartável criado para o teste.
- Resultado intermediário e resultado final: a primeira rodada achou ERR-05 e ERR-06. A segunda rodada passou.
- Como reproduzir: crie, abra, edite, pare e exclua um perfil de teste pela interface.
- Evidência: EV-09, EV-10, EV-11

### OP-07 - Borda pelo recurso do Windows 11
- Ferramentas usadas: `DwmSetWindowAttribute` com `DWMWA_BORDER_COLOR`.
- Comandos exatos, na ordem de execução: EV-12.
- Parâmetros e configurações: cor `ff3c31`.
- Resultado intermediário e resultado final: a cor funcionou com 1 pixel. O recurso não permite escolher a espessura.
- Como reproduzir: NÃO DISPONÍVEL. O código foi substituído antes do primeiro commit.
- Evidência: EV-12

### OP-08 - Borda com cor e espessura
- Ferramentas usadas: Rust, API do Windows, PowerShell para medir os pixels.
- Comandos exatos, na ordem de execução: EV-13, EV-14, EV-15 e EV-16.
- Parâmetros e configurações: espessura de 0 a 12 pontos, cor livre.
- Resultado intermediário e resultado final: ERR-07 e ERR-08 foram corrigidos. As medições finais mostraram a cor correta nos quatro lados.
- Como reproduzir: edite um perfil, escolha a borda e abra o perfil.
- Evidência: EV-13, EV-14, EV-15, EV-16

### OP-09 - Preparação para publicar
- Ferramentas usadas: Bash, PowerShell, Cargo.
- Comandos exatos, na ordem de execução: EV-17 e EV-18.
- Parâmetros e configurações: `RUSTFLAGS="--remap-path-prefix=$(cygpath -w $HOME)=~"`
- Resultado intermediário e resultado final: ERR-09 e ERR-10 foram corrigidos. ERR-11 exigiu um novo teste.
- Como reproduzir: siga a seção `Publicação de uma versão` em `handoff.md`.
- Evidência: EV-17, EV-18

### OP-10 - Publicação da versão 0.2.0
- Ferramentas usadas: Git, GitHub CLI.
- Comandos exatos, na ordem de execução: EV-19.
- Parâmetros e configurações: e-mail `noreply` do GitHub no autor do commit.
- Resultado intermediário e resultado final: o repositório ficou público. O hash do arquivo publicado é igual ao local.
- Como reproduzir: não repita. A versão já existe.
- Evidência: EV-19

### OP-11 - Licença
- Ferramentas usadas: Git, GitHub CLI.
- Comandos exatos, na ordem de execução: EV-20.
- Parâmetros e configurações: texto da licença MIT fornecido pela API do GitHub.
- Resultado intermediário e resultado final: o GitHub reconhece a licença como MIT.
- Como reproduzir: não repita. A licença já existe.
- Evidência: EV-20

### OP-12 - Pesquisa de assinatura digital
- Ferramentas usadas: PowerShell, busca na web.
- Comandos exatos, na ordem de execução: EV-21. Fontes: EV-27.
- Parâmetros e configurações: nenhum.
- Resultado intermediário e resultado final: a máquina não tem certificado. A recomendação é o Certum Open Source na nuvem.
- Como reproduzir: `Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert`
- Evidência: EV-21, EV-27

### OP-13 - Correção da borda padrão
- Ferramentas usadas: Rust, PowerShell.
- Comandos exatos, na ordem de execução: EV-22 e EV-23.
- Parâmetros e configurações: borda padrão de 4 pontos, azul na conta principal.
- Resultado intermediário e resultado final: as duas janelas receberam borda no teste.
- Como reproduzir: `cargo test --locked borda_padrao`
- Evidência: EV-22, EV-23

### OP-14 - Publicação da versão 0.2.1
- Ferramentas usadas: Git, GitHub CLI, Cargo.
- Comandos exatos, na ordem de execução: EV-24.
- Parâmetros e configurações: mesmos da OP-09.
- Resultado intermediário e resultado final: o hash do arquivo publicado é igual ao local.
- Como reproduzir: não repita. Use a seção `Publicação de uma versão` em `handoff.md`.
- Evidência: EV-24, EV-26

### OP-15 - Trabalho em documento de outro projeto
- Ferramentas usadas: Bash, Python, Word.
- Comandos exatos, na ordem de execução: omitidos. O conteúdo é interno e não pertence a este projeto.
- Parâmetros e configurações: não se aplica.
- Resultado intermediário e resultado final: o usuário avisou o engano. O arquivo criado e as cópias temporárias foram apagados.
- Como reproduzir: não se aplica.
- Evidência: NÃO DISPONÍVEL neste documento, por sigilo.

### OP-16 - Consulta de câmbio e cupons
- Ferramentas usadas: busca na web.
- Comandos exatos, na ordem de execução: consulta das páginas listadas em EV-27.
- Parâmetros e configurações: cotação de 2026-12-23.
- Resultado intermediário e resultado final: o certificado de € 49 equivale a cerca de R$ 296, sem IOF. Nenhum cupom foi confirmado.
- Como reproduzir: abra as páginas de EV-27.
- Evidência: EV-27

### OP-17 - Auditoria e fechamento
- Ferramentas usadas: Bash, PowerShell, Python, Git, Cargo.
- Comandos exatos, na ordem de execução: `git status`, `git log --oneline -20`, `git diff --stat`, `cargo test --locked`, `cargo clippy --locked --all-targets`, `cargo build --release --locked`.
- Parâmetros e configurações: compilação sem `RUSTFLAGS`.
- Resultado intermediário e resultado final: testes, clippy e compilação passaram. O comando excedeu o limite de tempo (ERR-13).
- Como reproduzir: execute os comandos acima na pasta `gerenciador`.
- Evidência: EV-25, EV-26

## 5. Erros identificados (módulo de diagnóstico de falha)

### ERR-01 - Compilação falhou com a biblioteca sysinfo
- Operação em que ocorreu: OP-04
- Mensagem original do erro (dados sensíveis ocultos): `error[E0599]: no method named 'refresh_processes_specifics' found for enum 'Result<T, E>'`
- Condições que provocaram o erro: uso de `System::new()` na versão 0.40 da sysinfo.
- Causa comprovada: nessa versão, `System::new()` devolve um `Result`.
- Hipótese não confirmada: nenhuma.
- Impacto técnico e operacional: o projeto não compilava.
- Severidade (Alta / Média / Baixa) e justificativa: Baixa. O erro apareceu antes do primeiro uso.
- Evidência: EV-05

### ERR-02 - Teste do ciclo real falhou ao minimizar
- Operação em que ocorreu: OP-04
- Mensagem original do erro (dados sensíveis ocultos): `assertion failed: unsafe { IsIconic(h) }.as_bool()`
- Condições que provocaram o erro: o teste esperava 500 ms depois de minimizar a janela.
- Causa comprovada: NÃO DISPONÍVEL.
- Hipótese não confirmada: Hipótese: a janela levou mais de 500 ms para minimizar.
- Impacto técnico e operacional: o teste manual falhou uma vez. O mesmo teste passou na repetição.
- Severidade (Alta / Média / Baixa) e justificativa: Baixa. O erro está no teste, e não no aplicativo.
- Evidência: EV-06

### ERR-03 - Comando do ciclo real ficou preso
- Operação em que ocorreu: OP-04
- Mensagem original do erro (dados sensíveis ocultos): `Command did not complete within its 240s timeout`
- Condições que provocaram o erro: o teste falhou e deixou o ChatGPT de teste aberto.
- Causa comprovada: o teste terminou em 3,51 s, mas o comando levou 4 min 14 s.
- Hipótese não confirmada: Hipótese: o ChatGPT de teste herdou e manteve aberta a saída do comando.
- Impacto técnico e operacional: atraso de cerca de 4 minutos.
- Severidade (Alta / Média / Baixa) e justificativa: Baixa. Só a sessão de teste foi afetada.
- Evidência: EV-06

### ERR-04 - Compilação da interface falhou
- Operação em que ocorreu: OP-05
- Mensagem original do erro (dados sensíveis ocultos): `error[E0502]: cannot borrow '*self' as immutable because it is also borrowed as mutable`
- Condições que provocaram o erro: chamada de `self.t(...)` junto com `&mut self.novo`.
- Causa comprovada: empréstimo mutável e imutável do mesmo objeto na mesma chamada.
- Hipótese não confirmada: nenhuma.
- Impacto técnico e operacional: a interface não compilava.
- Severidade (Alta / Média / Baixa) e justificativa: Baixa. O compilador bloqueou o erro.
- Evidência: EV-08

### ERR-05 - Parar um perfil demorava 8 segundos
- Operação em que ocorreu: OP-04
- Mensagem original do erro (dados sensíveis ocultos): `parar: ok em 8.3227755s`
- Condições que provocaram o erro: parada de um perfil com vários processos.
- Causa comprovada: a varredura leva cerca de 30 ms e não explica a demora (EV-07).
- Hipótese não confirmada: Hipótese: o método `kill` da sysinfo chama o `taskkill` para cada processo.
- Impacto técnico e operacional: a interface demorava para confirmar a parada.
- Severidade (Alta / Média / Baixa) e justificativa: Média. O usuário percebe a demora.
- Evidência: EV-06, EV-07

### ERR-06 - Menu ficava aberto com teclado ou leitor de tela
- Operação em que ocorreu: OP-06
- Mensagem original do erro (dados sensíveis ocultos): `NAO ACHEI Parar: Diretoria TI` (nome de teste; a evidência oculta esse nome)
- Condições que provocaram o erro: ativação de um item de menu por acessibilidade.
- Causa comprovada: o menu só se fechava sozinho com o clique do mouse.
- Hipótese não confirmada: nenhuma.
- Impacto técnico e operacional: o menu aberto impedia os comandos seguintes.
- Severidade (Alta / Média / Baixa) e justificativa: Média. O erro afeta a acessibilidade.
- Evidência: EV-09, EV-10

### ERR-07 - ChatGPT de teste não abriu com pasta de usuário falsa
- Operação em que ocorreu: OP-08
- Mensagem original do erro (dados sensíveis ocultos): sem mensagem. O processo do ChatGPT de teste não estava ativo na conferência.
- Condições que provocaram o erro: `USERPROFILE` apontava para uma pasta temporária.
- Causa comprovada: NÃO DISPONÍVEL. A troca da pasta de usuário coincidiu com a falha.
- Hipótese não confirmada: Hipótese: o ChatGPT depende de dados da pasta de usuário real.
- Impacto técnico e operacional: o teste da borda não rodou.
- Severidade (Alta / Média / Baixa) e justificativa: Baixa. Só o método de teste foi afetado.
- Evidência: EV-14

### ERR-08 - Borda aparecia escurecida
- Operação em que ocorreu: OP-08
- Mensagem original do erro (dados sensíveis ocultos): `normal: esq ac2821 dir ab2821 topo c72f26 base 6c1915` (esperado `ff3c31`)
- Condições que provocaram o erro: borda colocada atrás da janela do ChatGPT.
- Causa comprovada: a sombra do ChatGPT cobria a borda. A cor ficou correta com a borda acima da janela.
- Hipótese não confirmada: nenhuma.
- Impacto técnico e operacional: a cor exibida era diferente da cor escolhida.
- Severidade (Alta / Média / Baixa) e justificativa: Média. A cor identifica a conta.
- Evidência: EV-15, EV-16

### ERR-09 - Fresta de 1 pixel entre a borda e a janela
- Operação em que ocorreu: OP-08
- Mensagem original do erro (dados sensíveis ocultos): sem mensagem. A fresta apareceu na captura de tela.
- Condições que provocaram o erro: janela em tamanho normal.
- Causa comprovada: o Windows desenha uma linha de 1 pixel na janela.
- Hipótese não confirmada: nenhuma.
- Impacto técnico e operacional: defeito visual.
- Severidade (Alta / Média / Baixa) e justificativa: Baixa. O defeito era só visual.
- Evidência: EV-17

### ERR-10 - Nome do usuário dentro do executável
- Operação em que ocorreu: OP-09
- Mensagem original do erro (dados sensíveis ocultos): `<USUARIO>: 1` na busca dentro do executável.
- Condições que provocaram o erro: compilação na pasta pessoal do usuário.
- Causa comprovada: sem `--remap-path-prefix`, a compilação local tem 435 ocorrências do nome (EV-26).
- Hipótese não confirmada: NÃO DISPONÍVEL. A origem da ocorrência única de 23/12 não foi identificada.
- Impacto técnico e operacional: exposição de um dado pessoal em arquivo público.
- Severidade (Alta / Média / Baixa) e justificativa: Média. O dado seria público, mas não é uma credencial.
- Evidência: EV-18, EV-26

### ERR-11 - Teste de ordem das janelas foi inconclusivo
- Operação em que ocorreu: OP-08 e OP-09
- Mensagem original do erro (dados sensíveis ocultos): `coberta: esq ff3c31 (nao pode ser ff3c31)`
- Condições que provocaram o erro: o teste tentou cobrir a borda com outra janela.
- Causa comprovada: a janela de teste não passou para a frente (`gerenciador na frente: False`).
- Hipótese não confirmada: nenhuma.
- Impacto técnico e operacional: o teste não provava a ordem das janelas.
- Severidade (Alta / Média / Baixa) e justificativa: Baixa. O erro estava no procedimento de teste.
- Evidência: EV-16, EV-17

### ERR-12 - Conta principal sem borda
- Operação em que ocorreu: OP-13
- Mensagem original do erro (dados sensíveis ocultos): sem mensagem. O usuário relatou: "ele não esta pintando o segundo perfil".
- Condições que provocaram o erro: conta principal sem configuração salva.
- Causa comprovada: o código definia espessura 0 para a conta principal.
- Hipótese não confirmada: nenhuma.
- Impacto técnico e operacional: uma das janelas não tinha identificação visual.
- Severidade (Alta / Média / Baixa) e justificativa: Média. O usuário entendeu o padrão como falha.
- Evidência: EV-22

### ERR-13 - Verificação final excedeu o limite de tempo
- Operação em que ocorreu: OP-17
- Mensagem original do erro (dados sensíveis ocultos): `Command did not complete within its 400s timeout`
- Condições que provocaram o erro: testes, clippy e compilação em sequência.
- Causa comprovada: o Cargo recompilou as bibliotecas. Só a etapa de testes levou 5 min 37 s.
- Hipótese não confirmada: Hipótese: a ausência de `RUSTFLAGS` invalidou o cache anterior.
- Impacto técnico e operacional: a verificação terminou em segundo plano, sem perda de resultado.
- Severidade (Alta / Média / Baixa) e justificativa: Baixa. Só o tempo foi afetado.
- Evidência: EV-25

## 6. Correções realizadas (módulo de ação corretiva)

### ERR-01
- Solução adotada e justificativa: tratar o `Result` com `expect`. Sem a lista de processos, o aplicativo não funciona.
- Comandos exatos: EV-06.
- Arquivos modificados: `gerenciador/src/nucleo.rs`
- Estado anterior e estado posterior: não compilava; compila.
- Teste após a correção: TST-01
- Evidência da resolução: EV-06
- Risco residual: nenhum identificado.
- Medida para evitar recorrência: manter o `Cargo.lock` no repositório.
- Situação final: Corrigido

### ERR-02
- Solução adotada e justificativa: trocar a espera fixa por uma espera com repetição.
- Comandos exatos: EV-08.
- Arquivos modificados: `gerenciador/src/nucleo.rs` (teste `ciclo_real`)
- Estado anterior e estado posterior: espera de 500 ms; espera com limite maior.
- Teste após a correção: TST-03. O teste não foi repetido depois da mudança.
- Evidência da resolução: NÃO DISPONÍVEL
- Risco residual: o teste manual pode falhar em máquina lenta.
- Medida para evitar recorrência: usar `aguardar` nos testes com janelas.
- Situação final: Pendente

### ERR-03
- Solução adotada e justificativa: encerrar a instância de teste e gravar a saída em arquivo.
- Comandos exatos: EV-06.
- Arquivos modificados: nenhum no projeto.
- Estado anterior e estado posterior: comando preso; comando concluído em 18,9 s.
- Teste após a correção: TST-02
- Evidência da resolução: EV-06
- Risco residual: o problema volta se o teste falhar com o ChatGPT aberto.
- Medida para evitar recorrência: executar o ciclo real com a saída em arquivo.
- Situação final: Corrigido

### ERR-04
- Solução adotada e justificativa: calcular o texto antes da chamada.
- Comandos exatos: EV-08.
- Arquivos modificados: `gerenciador/src/main.rs`
- Estado anterior e estado posterior: não compilava; compila.
- Teste após a correção: TST-01
- Evidência da resolução: EV-08
- Risco residual: nenhum identificado.
- Medida para evitar recorrência: nenhuma. O compilador detecta o erro.
- Situação final: Corrigido

### ERR-05
- Solução adotada e justificativa: chamar `TerminateProcess` direto e reduzir a espera inicial para 1,5 s.
- Comandos exatos: EV-08.
- Arquivos modificados: `gerenciador/src/nucleo.rs`
- Estado anterior e estado posterior: 8,3 s; 2,1 s.
- Teste após a correção: TST-05
- Evidência da resolução: EV-10
- Risco residual: o encerramento forçado pode perder um texto ainda não enviado.
- Medida para evitar recorrência: não usar o encerramento da sysinfo.
- Situação final: Corrigido

### ERR-06
- Solução adotada e justificativa: chamar `ui.close()` depois do clique, para cobrir teclado e leitor de tela.
- Comandos exatos: EV-10.
- Arquivos modificados: `gerenciador/src/main.rs`
- Estado anterior e estado posterior: menu aberto; menu fechado.
- Teste após a correção: TST-05
- Evidência da resolução: EV-10 (`menu fechou: True`)
- Risco residual: nenhum identificado.
- Medida para evitar recorrência: testar os menus por acessibilidade.
- Situação final: Corrigido

### ERR-07
- Solução adotada e justificativa: usar a pasta de usuário real com uma raiz separada, `.chatgpt-contas-teste`.
- Comandos exatos: EV-15.
- Arquivos modificados: nenhum. A troca da raiz foi temporária.
- Estado anterior e estado posterior: ChatGPT de teste não abria; ChatGPT de teste abre.
- Teste após a correção: TST-07
- Evidência da resolução: EV-15
- Risco residual: a troca manual da raiz pode ir para um commit por engano.
- Medida para evitar recorrência: conferir `git diff` depois de cada compilação de teste.
- Situação final: Corrigido

### ERR-08
- Solução adotada e justificativa: trocar a moldura atrás da janela por um aro acima dela, que ignora cliques.
- Comandos exatos: EV-16.
- Arquivos modificados: `gerenciador/src/borda.rs`
- Estado anterior e estado posterior: cor `ac2821`; cor `ff3c31`.
- Teste após a correção: TST-07
- Evidência da resolução: EV-16
- Risco residual: não testado com vários monitores nem com escala diferente de 100%.
- Medida para evitar recorrência: medir os pixels depois de mudar a borda.
- Situação final: Corrigido

### ERR-09
- Solução adotada e justificativa: avançar o aro 1 pixel para dentro da janela.
- Comandos exatos: EV-17.
- Arquivos modificados: `gerenciador/src/borda.rs`
- Estado anterior e estado posterior: fresta visível; linha com a cor da borda.
- Teste após a correção: TST-08
- Evidência da resolução: EV-17 (`1px: esq 9b7bff dir 9b7bff topo 9b7bff base 9b7bff`)
- Risco residual: nenhum identificado.
- Medida para evitar recorrência: medir também a linha de 1 pixel.
- Situação final: Corrigido

### ERR-10
- Solução adotada e justificativa: compilar com `--remap-path-prefix`, que troca a pasta pessoal por `~`.
- Comandos exatos: EV-17 e EV-24.
- Arquivos modificados: nenhum. A opção é passada por variável de ambiente.
- Estado anterior e estado posterior: nome presente; nenhuma ocorrência no executável publicado.
- Teste após a correção: TST-12
- Evidência da resolução: EV-26
- Risco residual: uma versão compilada sem a opção volta a expor o nome.
- Medida para evitar recorrência: seguir a seção `Publicação de uma versão` em `handoff.md`.
- Situação final: Corrigido

### ERR-11
- Solução adotada e justificativa: mandar o ChatGPT de teste para trás e medir os pixels de novo.
- Comandos exatos: EV-18.
- Arquivos modificados: nenhum.
- Estado anterior e estado posterior: teste inconclusivo; teste conclusivo.
- Teste após a correção: TST-09
- Evidência da resolução: EV-18
- Risco residual: nenhum identificado.
- Medida para evitar recorrência: confirmar qual janela está na frente antes de medir.
- Situação final: Corrigido

### ERR-12
- Solução adotada e justificativa: definir borda de 4 pontos e cor azul para a conta principal.
- Comandos exatos: EV-22.
- Arquivos modificados: `gerenciador/src/nucleo.rs`, `gerenciador/Cargo.toml`, `gerenciador/Cargo.lock`
- Estado anterior e estado posterior: espessura 0; espessura 4.
- Teste após a correção: TST-10
- Evidência da resolução: EV-23
- Risco residual: a cópia que o usuário executa ainda pode ser a 0.2.0.
- Medida para evitar recorrência: teste unitário `borda_padrao_distingue_a_conta_principal`.
- Situação final: Corrigido

### ERR-13
- Solução adotada e justificativa: aguardar o término em segundo plano e ler a saída.
- Comandos exatos: não houve novo comando de compilação.
- Arquivos modificados: nenhum.
- Estado anterior e estado posterior: comando interrompido no limite; comando concluído com código 0.
- Teste após a correção: TST-11
- Evidência da resolução: EV-25
- Risco residual: a primeira compilação em outra máquina também será demorada.
- Medida para evitar recorrência: executar a compilação completa em segundo plano.
- Situação final: Corrigido

## 7. Tentativas malsucedidas e caminhos abandonados

| Nº | Tentativa | Por que falhou ou foi abandonada | Evidência |
|---|---|---|---|
| 1 | Colorir a borda com `DWMWA_BORDER_COLOR` | O recurso desenha só 1 pixel, e o usuário pediu espessura | EV-12 |
| 2 | Colocar a moldura atrás da janela do ChatGPT | A sombra do ChatGPT escureceu a cor | EV-15 |
| 3 | Isolar o teste com `USERPROFILE` falso | O ChatGPT de teste não abriu | EV-14 |
| 4 | Encerrar processos com a biblioteca sysinfo | A parada levou 8,3 s | EV-06 |
| 5 | Usar o Azure Artifact Signing | O serviço não atende o Brasil | EV-27 |
| 6 | Achar um cupom para o certificado | Nenhum cupom foi confirmado | EV-27 |

## 8. Acertos e lições aprendidas

| Nº | O que funcionou | Por que funcionou | Pode ser reutilizado? | Evidência |
|---|---|---|---|---|
| 1 | Testar a segunda instância antes de escrever o script | O teste provou o isolamento | Sim | EV-03 |
| 2 | Medir a cor dos pixels da borda | A medição achou uma cor errada | Sim | EV-15, EV-16 |
| 3 | Usar uma raiz de teste separada | O perfil do usuário ficou intacto | Sim | EV-17 |
| 4 | Encerrar só processos com a marca do teste | A janela do usuário continuou aberta | Sim | EV-03, EV-04 |
| 5 | Comparar o hash do arquivo publicado com o local | A comparação prova que o arquivo é o mesmo | Sim | EV-19, EV-24 |
| 6 | Procurar dados pessoais antes de publicar | A busca achou o nome do usuário | Sim | EV-18 |

## 9. Testes e validações

| ID | Objetivo | Procedimento | Resultado esperado | Resultado obtido | Evidência | Situação |
|---|---|---|---|---|---|---|
| TST-01 | Validar as regras do núcleo | `cargo test --locked` | Todos passam | 6 passaram, 0 falharam, 2 ignorados | EV-25 | APROVADO |
| TST-02 | Validar o ciclo de um perfil real | Teste manual `ciclo_real` | Abrir, minimizar, reabrir, parar e excluir | Todas as etapas passaram na repetição, em 22/12 | EV-06 | APROVADO |
| TST-03 | Repetir o ciclo real depois da mudança na espera | Teste manual `ciclo_real` | Passa | Não executado depois da mudança | - | NÃO EXECUTADO |
| TST-04 | Validar o script | Execução no PowerShell 5.1 e 7 | Uma instância isolada por conta | Uma instância por conta; nome inválido recusado | EV-04 | APROVADO |
| TST-05 | Validar a interface | UI Automation com perfil descartável | Editar, trocar idioma, parar e excluir | Todas as ações passaram na segunda rodada | EV-10, EV-11 | APROVADO |
| TST-06 | Validar o tamanho da janela | Maximizar, restaurar e reduzir | Mínimo de 560 x 420 | 560 x 420 | EV-11 | APROVADO |
| TST-07 | Validar a cor da borda | Medir pixels em cinco estados | `ff3c31` nos quatro lados | `ff3c31`; a borda some ao minimizar | EV-16 | APROVADO |
| TST-08 | Validar a fresta | Medir a linha de 1 pixel | Cor da borda | Cor da borda | EV-17 | APROVADO |
| TST-09 | Validar a ordem das janelas | Pôr o ChatGPT atrás de outra janela | A outra janela cobre a borda | A borda ficou coberta | EV-18 | APROVADO |
| TST-10 | Validar duas bordas ao mesmo tempo | Abrir a conta principal e um perfil | Uma borda por janela | As duas janelas receberam borda | EV-23 | APROVADO |
| TST-11 | Validar o código e a compilação | `cargo clippy` e `cargo build --release` | Sem avisos e sem erros | Os dois terminaram sem avisos | EV-25 | APROVADO |
| TST-12 | Conferir o arquivo publicado | Comparar hashes e procurar o nome do usuário | Hashes iguais e nenhuma ocorrência | Hashes iguais e 0 ocorrências | EV-26 | APROVADO |
| TST-13 | Validar o login com uma segunda conta | Login real em um perfil | Login independente | O executor não faz login por regra de segurança | - | NÃO EXECUTADO |
| TST-14 | Validar vários monitores e escala diferente de 100% | Mover a janela entre monitores | Borda correta | Não executado | - | NÃO EXECUTADO |
| TST-15 | Validar no Windows 10 | Executar o aplicativo | Funciona | Sem máquina disponível | - | BLOQUEADO |
| TST-16 | Validar em outra máquina | Seguir `handoff.md` | Compila e executa | Sem outra máquina na sessão | - | BLOQUEADO |

## 10. Matriz de rastreabilidade

| Operação | Arquivos | Erro | Correção | Teste | Evidência | Status |
|---|---|---|---|---|---|---|
| OP-01 | - | - | - | - | EV-01 | Concluído |
| OP-02 | - | - | - | - | EV-02, EV-03 | Concluído |
| OP-03 | `abrir-chatgpt.ps1` | - | - | TST-04 | EV-04 | Concluído |
| OP-04 | `src/nucleo.rs` | ERR-01, ERR-02, ERR-03, ERR-05 | Seção 6 | TST-01, TST-02, TST-03 | EV-05, EV-06, EV-07 | Concluído, com ERR-02 pendente |
| OP-05 | `src/main.rs`, `src/estilo.rs` | ERR-04 | Seção 6 | TST-01 | EV-08 | Concluído |
| OP-06 | `src/main.rs`, `src/estilo.rs` | ERR-06 | Seção 6 | TST-05, TST-06 | EV-09, EV-10, EV-11 | Concluído |
| OP-07 | `src/nucleo.rs` | - | - | - | EV-12 | Abandonado |
| OP-08 | `src/borda.rs` | ERR-07, ERR-08, ERR-09, ERR-11 | Seção 6 | TST-07, TST-08, TST-09 | EV-13, EV-14, EV-15, EV-16 | Concluído |
| OP-09 | `README.md`, `docs/`, `build.rs` | ERR-10, ERR-11 | Seção 6 | TST-08, TST-09, TST-12 | EV-17, EV-18 | Concluído |
| OP-10 | Commit `2c09a98` | - | - | - | EV-19 | Concluído |
| OP-11 | Commit `e807a74` | - | - | - | EV-20 | Concluído |
| OP-12 | - | - | - | - | EV-21, EV-27 | Concluído |
| OP-13 | `src/nucleo.rs` | ERR-12 | Seção 6 | TST-01, TST-10 | EV-22, EV-23 | Concluído |
| OP-14 | Commit `ead2488` | - | - | TST-12 | EV-24, EV-26 | Concluído |
| OP-15 | - | - | - | - | Omitida por sigilo | Revertido |
| OP-16 | - | - | - | - | EV-27 | Concluído |
| OP-17 | Documentos desta auditoria | ERR-13 | Seção 6 | TST-01, TST-11, TST-12 | EV-25, EV-26 | Concluído |

## 11. Pendências e riscos residuais

| Nº | Item | Impacto | Próxima ação |
|---|---|---|---|
| 1 | O executável não tem assinatura digital | O SmartScreen pode exibir um aviso | O usuário escolhe o certificado e valida a identidade |
| 2 | A Certum não confirmou preço final, validade nem documentos brasileiros (NÃO VERIFICADO) | A compra pode não servir | O usuário envia o e-mail à Certum. O envio é NÃO VERIFICADO |
| 3 | A cópia que o usuário executa, fora do projeto, é a 0.2.0 | A conta principal sem configuração não recebe borda | Fechar o gerenciador e copiar a 0.2.1 |
| 4 | `gerenciador-chatgpt-antigo.exe` está na raiz e não está em uso | Ocupa 6 MB | O usuário decide se apaga |
| 5 | A opção `--remap-path-prefix` não está em nenhum arquivo do projeto | Uma nova versão pode expor o nome do usuário | Criar um script de publicação ou uma GitHub Action |
| 6 | O projeto não fixa a versão do Rust | Outra versão pode gerar resultado diferente | Avaliar a criação de `rust-toolchain.toml` |
| 7 | O repositório não tem integração contínua | Os testes dependem de execução manual | Criar uma GitHub Action |
| 8 | O login com uma segunda conta não foi testado pelo executor | Uma falha de login só aparece no uso | O usuário confirma o login |
| 9 | Faltam testes com vários monitores, outra escala e Windows 10 | A borda pode ficar deslocada | Executar TST-14 e TST-15 |
| 10 | O aplicativo usa ajustes não documentados do ChatGPT | Uma atualização pode quebrar o aplicativo | Testar depois de cada atualização do ChatGPT |
| 11 | A tag `v0.2.0` é anterior à licença | O código dessa tag não tem o arquivo `LICENSE` | Usar a `v0.2.1` |
| 12 | ERR-02 não foi testado depois da mudança | O teste manual pode falhar | Executar TST-03 |
| 13 | Os documentos desta auditoria não têm commit | Eles existem só nesta máquina | O usuário decide. O repositório é público |

Caminhos absolutos e dependências locais encontrados no código:

- `gerenciador/src/nucleo.rs`: dois caminhos fictícios (`C:\Users\x`), só em testes. Eles não dependem desta máquina.
- `gerenciador/src/nucleo.rs`: o aplicativo depende do pacote `OpenAI.Codex_2p2nqsd0c76g0` da Microsoft Store.
- `gerenciador/src/nucleo.rs` e `abrir-chatgpt.ps1`: usam a pasta `.chatgpt-contas` do usuário atual.

## 12. Conclusão

- Estado final do projeto: versão 0.2.1 publicada, com código e executável no GitHub.
- Objetivos alcançados: script, aplicativo, borda configurável, publicação, licença e correção da borda padrão.
- Objetivos parcialmente alcançados: assinatura digital. A pesquisa terminou, mas não há certificado.
- Limitações: testes em uma só máquina. Não houve teste dedicado a vários monitores nem a outras escalas.
- Lacunas de evidência: ERR-02 sem novo teste; causa de ERR-07 não comprovada; OP-15 omitida por sigilo.
- Próximos passos: decidir o certificado, automatizar a publicação e executar os testes pendentes.

## 13. Lista de evidências

| ID | Tipo | Localização (arquivo, commit ou seção) |
|---|---|---|
| EV-01 | Comandos e saídas | `evidencias/EV-01-analise-repositorio.txt` |
| EV-02 | Comandos e saídas | `evidencias/EV-02-instalacao-chatgpt.txt` |
| EV-03 | Comandos e saídas | `evidencias/EV-03-segunda-instancia.txt` |
| EV-04 | Comandos e saídas | `evidencias/EV-04-script.txt` |
| EV-05 | Comandos e saídas | `evidencias/EV-05-erro-sysinfo.txt` |
| EV-06 | Comandos e saídas | `evidencias/EV-06-ciclo-real.txt` |
| EV-07 | Comandos e saídas | `evidencias/EV-07-varredura.txt` |
| EV-08 | Comandos e saídas | `evidencias/EV-08-interface.txt` |
| EV-09 | Comandos e saídas | `evidencias/EV-09-interface-testes-1.txt` |
| EV-10 | Comandos e saídas | `evidencias/EV-10-interface-testes-2.txt` |
| EV-11 | Comandos e saídas | `evidencias/EV-11-interface-final.txt` |
| EV-12 | Comandos e saídas | `evidencias/EV-12-borda-dwm.txt` |
| EV-13 | Comandos e saídas | `evidencias/EV-13-borda-moldura.txt` |
| EV-14 | Comandos e saídas | `evidencias/EV-14-falha-pasta-falsa.txt` |
| EV-15 | Comandos e saídas | `evidencias/EV-15-cor-escurecida.txt` |
| EV-16 | Comandos e saídas | `evidencias/EV-16-aro.txt` |
| EV-17 | Comandos e saídas | `evidencias/EV-17-fresta-capturas.txt` |
| EV-18 | Comandos e saídas | `evidencias/EV-18-ordem-e-nome.txt` |
| EV-19 | Comandos e saídas | `evidencias/EV-19-publicacao-0.2.0.txt` |
| EV-20 | Comandos e saídas | `evidencias/EV-20-licenca.txt` |
| EV-21 | Comandos e saídas | `evidencias/EV-21-certificados.txt` |
| EV-22 | Comandos e saídas | `evidencias/EV-22-borda-principal.txt` |
| EV-23 | Comandos e saídas | `evidencias/EV-23-duas-bordas.txt` |
| EV-24 | Comandos e saídas | `evidencias/EV-24-publicacao-0.2.1.txt` |
| EV-25 | Saída de testes e compilação | `evidencias/EV-25-validacao-final.txt` |
| EV-26 | Estado do Git, versões e hashes | `evidencias/EV-26-estado-final.txt` |
| EV-27 | Fontes consultadas na web | `evidencias/EV-27-pesquisa-assinatura.txt` |
