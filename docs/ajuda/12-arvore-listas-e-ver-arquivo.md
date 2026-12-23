# Árvore, listas impressas e Ver arquivo

## Navegar pela árvore (Consultar > Explorar)

Em **Consultar**, a árvore tem duas visões, escolhidas em **Árvore**: procedimentos (grupo, subgrupo, forma) e **CID**. Cada linha mostra o código e quantos procedimentos há embaixo. Use **Recolher tudo** e **Abrir nível** para controlar a profundidade, e **Mostrar mais** quando a lista for longa. Ao lado, a **Prévia** mostra o item escolhido.

**Imprimir árvore** imprime só as linhas abertas, com o nome inteiro e sem os controles do programa.

## Imprimir e exportar a lista da busca

Depois de uma busca, **Imprimir lista** leva todos os procedimentos que passam nos filtros (a tela mostra uma página de cada vez) em uma tabela simples. **Exportar** grava a planilha com a lista inteira.

- A impressão leva no máximo **3.000** procedimentos; acima disso o papel avisa e você usa **Exportar** para a lista completa.
- Se o filtro **Ligado a** estiver ativo, a linha de fonte no papel diz a qual código a lista está ligada.
- Procedimento achado só na descrição oficial vem marcado com **(descrição)**.

**Não provado no Windows:** a impressão da lista da busca e da árvore passou no WebView2 em 23/12; o texto do filtro "Ligado a" na linha de fonte é novo e só passou nos testes automáticos (Linux).

## Ver arquivo (Conferir arquivo > Ver arquivo DBF/DBC)

Abre um arquivo de produção (por exemplo PAMS ou RDMS) e mostra os registros, o CRC e os códigos de procedimento que não existem no SIGTAP. Use **Escolher arquivo de dados** (e **Escolher definição (.def)** se precisar), depois **Anterior** e **Próxima** para percorrer. **Conferir códigos com SIGTAP e CNES** procura os códigos que não existem.

O bloco **Dicionário dos campos** mostra a descrição oficial de cada campo **só quando há fonte**: o título diz quantos campos têm descrição ("23 de 62", por exemplo). Campo sem fonte fica sem texto; o programa não inventa significado.

## Limite

Ver arquivo é só leitura. Ele não corrige nem envia o arquivo.
