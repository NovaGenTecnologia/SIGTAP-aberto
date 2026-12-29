# Serviço de votos TUSS × SIGTAP

Cloudflare Worker + D1. Só recebe votos; o consenso é calculado e assinado pelo mantenedor (`sa-cli`), fora daqui.
Sem dependências: `npm test` roda em Node 22 ou mais novo (D1 simulado com `node:sqlite`).

## Contrato
- `POST /v1/votos` (JSON, até 8 KB): `{"v":1,"chave":"<32 hex>","pow":"<nonce>","votos":[{"t":"<8 dígitos>","s":"<10 dígitos>","v":1|-1}]}`. Até 50 votos por envio.
- `pow` só é exigido na primeira vez de uma chave: `sha256("<chave>:<pow>")` com `POW_BITS` bits zero à esquerda (16 em produção).
- `GET /v1/exportar[?depois=N]` com `Authorization: Bearer <TOKEN_EXPORTAR>`: devolve `votos.csv` (`co_tuss;co_sigtap;voto;dia;chave`), até 50.000 linhas; `x-proximo` traz o `depois` da página seguinte.

## O que fica no banco
Hash da chave (a chave não é guardada), códigos TUSS e SIGTAP, voto, dia (UTC) e contadores diários. O endereço de rede só passa pelo limitador da Cloudflare e não é gravado.

## Limites (variáveis em `wrangler.toml`)
Votos por instalação por dia, total por instalação, chaves novas por dia e votos por dia no total; os totais mantêm o uso dentro do plano gratuito.

## Rodar local
`npm test`. Prova com D1 de verdade: `wrangler d1 execute consenso --local --file=schema.sql` e `wrangler dev --local` (sem conta).
