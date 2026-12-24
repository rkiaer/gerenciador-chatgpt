# Memória do projeto

Fatos e regras duráveis. O histórico está em `docs/auditoria/`.

## Decisões consolidadas

- O projeto é público e usa a licença MIT.
- O README credita o projeto `ccheney/chatgpt-multi-account` como inspiração.
- O nome da empresa do autor não aparece no código, no executável nem nos documentos.
- Todos os perfis nascem com borda.

## Convenções

- Escreva o código, os comentários e os commits em português.
- Mantenha os textos da interface em português e em inglês.
- Mantenha `nucleo.rs` sem dependência da interface.
- Use o e-mail `noreply` do GitHub nos commits.
- Peça a aprovação do usuário antes de commit, envio ou publicação.

## Restrições

- Nunca publique a pasta `.chatgpt-contas`. Ela contém logins.
- Nunca publique um executável compilado sem `--remap-path-prefix`.
- Não encerre nem altere as janelas do ChatGPT do usuário durante os testes.

## Soluções comprovadas

- Para testar, troque temporariamente a raiz para `.chatgpt-contas-teste`. Restaure o código e confira o `git diff`.
- Para validar a borda, meça a cor dos pixels nos quatro lados.
- Para encerrar instâncias de teste, filtre os processos pela pasta do teste.
- Para trocar o executável em uso, renomeie o antigo e copie o novo.
- Para validar uma publicação, compare o hash do arquivo publicado com o hash local.

## Tentativas que não funcionaram

- `DWMWA_BORDER_COLOR`: aceita a cor, mas não a espessura.
- Moldura atrás da janela: a sombra do ChatGPT escurece a cor.
- `USERPROFILE` falso nos testes: o ChatGPT não abriu.
- Encerramento de processos pela sysinfo: a parada levou 8,3 s.
- Azure Artifact Signing: não atende o Brasil.

## Lições aprendidas

- O X do ChatGPT só esconde a janela na bandeja. O processo continua.
- A pasta de instalação do ChatGPT muda a cada atualização. Localize o pacote sempre.
- Menus do egui não se fecham sozinhos por teclado ou leitor de tela. Chame `ui.close()`.
- Um padrão diferente para um só perfil parece uma falha.
- A assinatura digital não elimina o aviso do SmartScreen de imediato.
