# Prompt de continuidade

Abra o Claude Code na raiz do projeto e envie o texto abaixo.

```text
Continue o projeto Gerenciador do ChatGPT. Execute estas ações, nesta ordem:

1. Leia handoff.md, sdd.md, memory.md e o registro de auditoria mais recente em docs/auditoria/ (arquivo AUDITORIA.md da pasta com a data mais recente).
2. Verifique o estado dos arquivos com "git status" e "git log --oneline -20". Compare o resultado com o que o handoff.md informa.
3. Valide o ambiente com a seção "Execução em outra máquina" do handoff.md. Execute os testes com "cargo test --locked" na pasta gerenciador. Não execute os testes ignorados, porque eles abrem o ChatGPT de verdade.
4. Informe o último ponto validado, o resultado da validação do ambiente e o próximo passo.
5. Aguarde a minha confirmação antes de alterar arquivos.

Regras:
- Responda em português do Brasil.
- Não feche nem altere as janelas do ChatGPT que estiverem abertas.
- Não leia o conteúdo da pasta .chatgpt-contas. Ela contém logins.
- Peça a minha aprovação antes de commit, envio ou publicação. O repositório é público.
```
