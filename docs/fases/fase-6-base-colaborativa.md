# Base colaborativa: ameaças e primeira versão (29/12)

Parte de o projeto completo (opções, custos, licença). Princípio: **o repositório é público, então a defesa não pode depender de segredo no programa**. A chave pública de verificação pode estar no código; limites finos ficam só na configuração do servidor.

## Cortes para a versão 1 (mais simples e funcional)
- Sem login, sem reputação, sem grau votado, sem decaimento por idade. Voto = (par, +1/−1). O grau fica o do catálogo.
- O consenso **não vai direto ao programa**: o servidor só acumula; o mantenedor gera o arquivo `consenso.csv` por comando (CLI), revisa o que diverge da ANS e **assina**. O programa só aceita arquivo assinado. Isso corta a maior parte da manipulação: nenhum voto muda um programa sem passar por uma revisão humana de quem muda par oficial.
- Fila local de votos pendentes; envio manual ou ao abrir, só se o usuário tiver ligado.
- Sem tela de reputação, sem esquecer voto no v1 (o voto é anônimo e sem IP; "esquecer" volta no v2 se houver demanda).

## Ameaças e resposta
| Ameaça | Resposta v1 |
|---|---|
| Muitas chaves (Sybil) | Não dá para impedir de vez. Limite no servidor por IP/dia e por chave/dia (valores só na configuração), prova de trabalho ao registrar, chave nova com peso baixo até concordar com o consenso, mínimo de usuários distintos e margem. A decisão final sobre par oficial é humana. |
| Robôs | Prova de trabalho + limite por IP; voto sem chave registrada é recusado. |
| Repetição de envio / replay | Voto assinado com contador por chave; o servidor guarda um voto por (chave, par): repetir é inofensivo. |
| Volume (DoS, custo) | Corpo máximo pequeno, lote máximo, recusa antes de gravar; no Free o pior caso é bloqueio até 00:00 UTC, sem cobrança. A leitura não passa pelo Worker. |
| Consenso adulterado | Arquivo assinado pelo mantenedor; programa recusa sem assinatura válida. A chave privada fica fora do repositório e do servidor. Servidor comprometido não consegue publicar. |
| Voto forjado em nome de outra chave | Assinatura Ed25519 por voto. |
| Vazamento | O servidor só tem: hash da chave pública, par, voto, dia. IP só em memória para o limite (não gravar). Nada de paciente, unidade, CNES, competência. |
| Injeção | Códigos validados (TUSS 8 dígitos, SIGTAP 10 dígitos) antes de qualquer uso; consultas parametrizadas no D1; CSV gerado sem texto livre. |
| Voto para derrubar de propósito um par bom | Estado "conflito" e par oficial exigem 8 usuários + limite maior; revisão humana antes de assinar. |
| Reversão | Voto novo da chave substitui; o mantenedor pode publicar consenso anterior; o programa guarda o último arquivo válido. |

## Chave de assinatura e revisão leve (orientação de 29/12)
- **Guarda**: a chave privada nunca vai ao repositório nem ao servidor. Fica em arquivo cifrado com senha, com duas cópias fora do computador de trabalho (por exemplo gerenciador de senhas e pendrive guardado), e a assinatura roda só na máquina do Gustavo.
- **Troca e perda**: o programa já nasce com **duas chaves públicas** aceitas: a atual e uma reserva, gerada junto e guardada à parte, fora do uso. Se a atual vazar ou se perder, passa-se a assinar com a reserva, sem esperar versão nova do programa; depois uma versão nova revoga a antiga e inclui outra reserva. Cada arquivo traz o número da chave que o assinou e um número de série crescente; o programa recusa série menor que a já aceita (impede voltar a um consenso antigo).
- **Revisão leve** (comando único, sem tela nova no v1): `sa-cli consenso-revisar` baixa os votos, calcula e mostra **só** (a) quantos pares mudam, (b) a lista curta dos que divergem da ANS ou mudam de par, com usuários e limite, e (c) o que sai do arquivo atual. Depois `sa-cli consenso-assinar --aceitar` gera e assina o `consenso.csv`. Sem divergência da ANS, a publicação é um passo só.

## Texto da tela Sobre (só o que é coletado e para quê)
"Participar da base colaborativa (desligado por padrão). Se ligar, o programa envia, quando você corrige ou confirma um par TUSS × SIGTAP: o código TUSS, o código SIGTAP, sua opinião (certo ou errado), o dia, e um identificador anônimo gerado neste computador. Serve para calcular, com a opinião de vários usuários, a relação mais provável entre os dois códigos. Nada de paciente, unidade, arquivos ou outros dados do programa é enviado."
Acrescentar uma linha (confirmado pelo Gustavo, 29/12): "O servidor recebe o endereço de rede da conexão, usado para limitar envios em excesso."

## PRs pequenos
1. Cálculo do consenso em Rust (`sa-tuss::consenso`) com os testes do protótipo.
2. Formato do voto, chave, assinatura e fila local (sem rede).
3. Worker + D1 rodando só local (miniflare/wrangler dev), com testes de abuso.
4. CLI do mantenedor para gerar e assinar o `consenso.csv`; leitura assinada no programa; texto da Sobre; tela.
5. Só então: passo a passo da conta Cloudflare com o Gustavo.
