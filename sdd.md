# SDD - Documento de projeto de software

Projeto: Gerenciador do ChatGPT, versão 0.2.1. Atualizado em 2026-12-24.

## Objetivo

Abrir várias janelas do ChatGPT Desktop no Windows, cada uma com uma conta. O projeto não altera o ChatGPT e não injeta código nele.

## Requisitos

| ID | Requisito | Situação |
|---|---|---|
| R1 | Isolar login, cookies e dados locais por perfil | Atendido |
| R2 | Manter a conta principal sem alteração | Atendido |
| R3 | Criar, abrir, trazer à frente, editar, parar e excluir perfis | Atendido |
| R4 | Mostrar as sessões com PID, tempo e memória | Atendido |
| R5 | Desenhar uma borda por perfil, com cor livre e espessura de 0 a 12 | Atendido |
| R6 | Manter a borda com o gerenciador fechado | Atendido |
| R7 | Oferecer a interface em português e inglês | Atendido |
| R8 | Assinar o executável | Pendente |

## Componentes

| Arquivo | Responsabilidade |
|---|---|
| `abrir-chatgpt.ps1` | Abre um perfil sem interface, com as mesmas pastas |
| `gerenciador/src/main.rs` | Interface e entrada do programa |
| `gerenciador/src/nucleo.rs` | Perfis, configuração, processos e janelas. Não depende da interface |
| `gerenciador/src/borda.rs` | Processo auxiliar que desenha as bordas |
| `gerenciador/src/estilo.rs` | Cores, fontes e componentes visuais |
| `gerenciador/build.rs` | Ícone e metadados do executável |

## Dados

```text
%USERPROFILE%\.chatgpt-contas\
  gerenciador.json        nome, ícone, cor e espessura de cada perfil
  <perfil>\codex\         valor de CODEX_HOME
  <perfil>\perfil\        dados do Electron, com o login
```

- O aplicativo grava o `gerenciador.json` em arquivo temporário e depois renomeia o arquivo.
- Um `gerenciador.json` inválido vira `gerenciador.json.invalido`.

## Fluxos

### Abrir um perfil

1. O núcleo localiza o ChatGPT pela família do pacote.
2. Se o perfil já está aberto, o núcleo traz a janela à frente.
3. Se não está, o núcleo inicia o ChatGPT com as três configurações do perfil.
4. A conta principal abre pelo mesmo atalho do menu Iniciar.

As três configurações são `CODEX_HOME`, `CODEX_ELECTRON_USER_DATA_PATH` e `--user-data-dir`.

### Parar um perfil

1. O núcleo pede o fechamento das janelas.
2. O núcleo espera até 1,5 segundo.
3. O núcleo encerra os processos restantes do perfil. Ele confere a hora de início para não atingir outro processo.

### Desenhar a borda

1. O gerenciador inicia o próprio executável com `--bordas`.
2. Uma trava nomeada impede dois processos auxiliares.
3. O auxiliar lê a configuração e procura as janelas a cada 1,2 segundo.
4. O auxiliar desenha um aro acima de cada janela. O aro ignora cliques.
5. O auxiliar termina quando não há perfil com borda aberto.

## Tecnologias e dependências

- Rust, edição 2024, alvo MSVC.
- eframe/egui 0.38, windows 0.101, sysinfo 0.40, serde 1, serde_json 1, winresource 0.1.
- Fonte Geist, sob a SIL Open Font License 1.1.
- ChatGPT Desktop da Microsoft Store, pacote `OpenAI.Codex_2p2nqsd0c76g0`.

As versões exatas estão em `gerenciador/Cargo.lock`.

## Decisões de projeto

| Decisão | Motivo |
|---|---|
| Janela própria para a borda | O recurso do Windows 11 desenha só 1 pixel |
| Borda acima da janela | A sombra do ChatGPT escurecia a borda colocada atrás |
| Processo auxiliar para a borda | A borda continua com o gerenciador fechado |
| `TerminateProcess` direto | A parada caiu de 8,3 s para 2,1 s |
| Exclusão pela Lixeira | O usuário pode recuperar o perfil |
| Borda padrão também na conta principal | A falta de borda parecia uma falha |

## Limites conhecidos

- O projeto depende de ajustes não documentados do ChatGPT.
- Faltam testes no Windows 10, com vários monitores e com escala diferente de 100%.

## Instalação, execução e publicação

As instruções estão em [handoff.md](handoff.md), nas seções `Execução em outra máquina` e `Publicação de uma versão`.
