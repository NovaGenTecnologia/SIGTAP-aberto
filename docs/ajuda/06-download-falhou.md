# O download falhou: o que fazer

Redes de hospital costumam bloquear FTP ou limitar a saída. O programa tem um caminho manual para isso.

## 1. Tente de novo

Clique em **Baixar de novo**. O programa usa uma conexão por servidor e retoma de onde parou, por cortesia com o servidor do DATASUS. **Cancelar** funciona em poucos segundos e não deixa arquivo parcial.

## 2. Se o servidor estiver fora do ar

O FTP do DATASUS cai de vez em quando. Espere e tente mais tarde. O que já foi baixado continua válido.

## 3. Se a rede bloquear: baixar à mão e importar

1. Em **Dados**, a aba da fonte (SIGTAP, CNES ou Produção) tem o passo a passo e o endereço oficial para baixar os arquivos num computador com acesso (ou fora da rede do hospital).
2. Copie os arquivos para uma pasta.
3. Clique em **Importar de pasta** (ou **Escolher pasta com os arquivos**, no assistente) e escolha essa pasta.

O programa confere o arquivo antes de carregar; se não for o esperado, ele diz o que está errado.

## 4. Se o banco ficar danificado

Ao abrir, o programa confere a integridade. Se algo estiver danificado, guarda o arquivo ruim numa pasta à parte e refaz o banco a partir dos ZIPs guardados.

## Pedindo ajuda

Abra uma *issue* descrevendo a mensagem que apareceu e o passo. **Não envie arquivo de paciente.**
