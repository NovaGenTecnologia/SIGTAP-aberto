# Ligações TUSS × SIGTAP e pedido de suporte

## Ligações TUSS × SIGTAP

Na ficha de um procedimento, o bloco **Ligações com a TUSS** lista os códigos TUSS ligados a ele. Em **Consultar > Consultar item TUSS** acontece o inverso: o item TUSS mostra os procedimentos SIGTAP ligados. Cada ligação traz **origem**, **grau** e **data**.

- A relação oficial dentro do SIGTAP vem vazia; o mapa do programa junta os pares publicados pela ANS, os que você revisou e pares por **semelhança de texto**.
- Par por semelhança vem marcado **não confirmado**: é pista para revisar na aba **Revisar TUSS × SIGTAP**, não equivalência.
- A TUSS completa não vem com o programa: ela é baixada da ANS. Sem ela os pares aparecem sem o nome do termo, com a orientação de baixar. Código que não existe na versão baixada vem marcado "fora da versão".
- Na aba **Conferir XML TISS**, o relatório também lista as ligações dos procedimentos do arquivo.

## Pedir ajuda sem expor paciente

Em **Sobre**, o botão **Copiar diagnóstico para o suporte** (ou `sigtap-aberto-cli diagnostico`) copia um texto com versão, sistema, competências carregadas e tamanhos dos bancos. Antes de gravar, o programa remove CPF, CNS, números de AIH e APAC, e-mail e caminhos de usuário. **Leia o texto antes de colar** em qualquer lugar.

Provado no Windows com log sintético. Um número ou nome fora desses padrões pode escapar: por isso a leitura antes de colar.
