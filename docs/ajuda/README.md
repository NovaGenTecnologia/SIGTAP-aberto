# Manual do faturista

Guia curto, por tarefa, para quem fatura no SUS e usa o SIGTAP Aberto. Cada página diz o que clicar, o que esperar e o que fazer quando algo não sai como esperado.

> **Ferramenta não oficial.** Sem vínculo com o Ministério da Saúde, o DATASUS ou a ANS. Confira no SIGTAP oficial antes de faturar. Nenhum resultado do programa garante a aprovação da produção.

## Tarefas

1. [Achar um procedimento e conferir o que ele exige](01-achar-procedimento.md)
2. [Ver o que mudou na competência](02-o-que-mudou.md)
3. [Conferir BPA, APAC, RAAS ou CIHA antes de enviar](03-conferir-arquivo.md)
4. [Ler o relatório de achados](04-ler-o-relatorio.md)
5. [Preparar os dados: baixar competências e escolher o escopo](05-preparar-os-dados.md)
6. [O download falhou: o que fazer](06-download-falhou.md)
7. [O que o programa não faz](07-o-que-nao-faz.md)
8. [Regras da conferência: lista completa](08-regras-de-conferencia.md)
9. [Simular a produção e ver quanto a tabela paga](09-simular-e-valorizar.md)
10. [Comparar remessas e conferir por rotina (linha de comando)](10-comparar-e-rotina.md)
11. [Ligações TUSS × SIGTAP e pedido de suporte](11-tuss-e-suporte.md)
12. [Árvore, listas impressas e Ver arquivo](12-arvore-listas-e-ver-arquivo.md)
13. [Painel da unidade: produção, rejeições e cadastro](13-painel-da-unidade.md)
14. [Vigilância (SIM e SINASC) pela linha de comando](14-vigilancia-por-linha-de-comando.md)

## As telas, em uma linha cada

O menu lateral tem seis telas:

- **Painel**: escolher a sua unidade e ver o que ela produz, o que o SIA/SIH rejeitou e o que falta carregar.
- **Consultar**: busca, árvores (procedimentos e CIDs) e a ficha completa do procedimento.
- **Mudanças**: o que mudou entre duas competências e quanto isso pesa.
- **Simulador**: quanto a tabela SIGTAP paga por uma lista de procedimentos e quantidades.
- **Conferir arquivo**: conferência pré-envio dos arquivos de faturamento.
- **Dados**: o que está baixado (SIGTAP, CNES, Produção), com atualizar, importar e apagar.

O botão **Sobre**, no rodapé, mostra a versão, procura atualizações e leva a este manual.

## Privacidade, em uma frase

O programa roda só no seu computador: arquivo de faturamento é lido localmente, o relatório nunca traz o conteúdo de um campo e nada de paciente vai para log, telemetria ou internet.

## Achou algo diferente do site oficial?

Vale o site oficial. Abra uma *issue* no repositório com o código do procedimento e a competência. **Não cole dado de paciente.**
