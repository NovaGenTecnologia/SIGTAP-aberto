# Serviço de votos TUSS × SIGTAP

Cloudflare Worker + D1. Só recebe votos; o consenso é calculado e assinado pelo mantenedor (`sa-cli`), fora daqui.
Sem dependências: `npm test` roda em Node 22 ou mais novo (D1 simulado com `node:sqlite`).

## Contrato
- `POST /v1/votos` (JSON, até 8 KB): `{"v":1,"chave":"<32 hex>","pow":"<nonce>","votos":[{"t":"<8 dígitos>","s":"<10 dígitos>","v":1|-1}]}`. Até 50 votos por envio.
- `pow` só é exigido na primeira vez de uma chave: `sha256("<chave>:<AAAA-MM-DD UTC>:<pow>")` com `POW_BITS` bits zero à esquerda (20 em produção); vale para o dia de hoje ou de ontem.
- `GET /v1/exportar[?depois=N]` com `Authorization: Bearer <TOKEN_EXPORTAR>`: devolve `votos.csv` (`co_tuss;co_sigtap;voto;dia;chave`), até 50.000 linhas; `x-proximo` traz o `depois` da página seguinte.

## O que fica no banco
Hash da chave (a chave não é guardada), códigos TUSS e SIGTAP, voto, dia (UTC) e contadores diários. O endereço de rede só passa pelo limitador da Cloudflare e não é gravado.

## Limites (variáveis em `wrangler.toml`)
Votos por instalação por dia, total por instalação, chaves novas por dia e votos por dia no total; os totais mantêm o uso dentro do plano gratuito.

## Rodar local
`npm test`. Prova com D1 de verdade: `wrangler d1 execute consenso --local --file=schema.sql` e `wrangler dev --local` (sem conta).

## Riscos que sobram (revisão de segurança, 29/12)
- **Calar os votos de propósito** (esgotar o teto diário com chaves novas): reduzido com uma parte do teto só para chaves com menos de 2 dias, prova de trabalho presa ao dia e limite por conexão. Não dá para zerar: o efeito é atrasar o envio até o dia seguinte, e a fila local do programa reenvia.
- **Muitas chaves votando no mesmo par** (conseguir "5 usuários"): o servidor não impede; a defesa é a revisão do mantenedor antes de assinar (o consenso nunca vai direto ao programa).
- **Hash da chave**: a chave tem 128 bits sorteados, então o hash não se adivinha por lista; vazamento do banco não permite votar em nome de ninguém.
- **Exportação**: comparação do token em tempo constante; sem token configurado a rota não existe.
- **Registros**: observabilidade e registros de invocação desligados em `wrangler.toml`; o código não grava nada em log. O endereço de rede ainda é visto pela Cloudflare ao receber a conexão (a Sobre diz isso).
