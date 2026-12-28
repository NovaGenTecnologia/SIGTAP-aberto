# Preparar os dados: baixar competências e escolher o escopo

Tudo fica numa pasta ao lado do programa, sem instalador nem administrador.

## Primeira vez

O assistente baixa a Tabela Unificada vigente e o território (IBGE e regiões de saúde). Depois pergunta o **estado** (**Seu estado**), o que guardar do CNES (a UF toda, **Só uma região de saúde**, **Só uma macrorregião de saúde** ou **Só um município**) e a sua **unidade**. Dá para mudar tudo depois em **Dados**.

## Em Dados

- **SIGTAP**: escolha **Só a vigente**, **Últimas 6**, **Últimas 12**, **Últimas 24** ou **Todas** as competências.
- **CNES**: **Baixar CNES** da UF; **Atualizar** quando há mês novo; **Reconstruir** refaz o banco dos arquivos guardados.
- **Produção**: SIA e SIH da UF (só totais por estabelecimento; o arquivo com dado de paciente é apagado depois da soma). A coluna **Escopo** mostra o recorte e dá para trocá-lo.
- **Verificar atualizações**: o programa **não baixa nada sem você mandar**.

## Escopo menor = carga mais leve

Município ou região de saúde reduzem o tamanho e o tempo; o programa avisa quando uma análise é **parcial** por causa do escopo.

## Atenção

- **Apagar** remove o que foi baixado da pasta do programa; os ZIPs do SIGTAP ficam guardados para reconstruir o banco, a menos que você use **Apagar ZIPs já carregados** e confirme.
- Se o programa baixar um ZIP republicado pelo DATASUS com o mesmo nome, a versão anterior fica guardada na subpasta `anteriores`.
