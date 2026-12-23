import { useQuery } from "@tanstack/react-query";
import { useState } from "react";
import { tussConsultar } from "../../api/comandos";
import { Botao } from "../../componentes/base/Botao";
import { Carregando, EstadoErro } from "../../componentes/dominio/Estados";
import { ir } from "../../shell/rotas";
import { mascararProcedimento } from "../../util/campos";
import { DetalheDoPar } from "./ParesTuss";
import { AVISO_FORA_DA_VERSAO } from "./modelo/tuss";

/** Consulta de itens TUSS (código ou palavras do termo) com os procedimentos SIGTAP ligados (sentido TUSS → SIGTAP). */
export function ConsultarTuss({ busca }: { busca: string }) {
  const [texto, setTexto] = useState(busca);
  const alvo = busca.trim();
  const q = useQuery({ queryKey: ["tuss_consultar", alvo], queryFn: () => tussConsultar(alvo), enabled: alvo !== "" });
  const enviar = () => ir("consultar", "tuss", ...(texto.trim() ? [texto.trim()] : []));
  return (
    <div className="consultar consultar-tuss">
      <header className="consultar__titulo">
        <h1>Consultar item TUSS</h1>
        <Botao variante="discreto" onPress={() => ir("consultar")}>Voltar para Consultar</Botao>
      </header>
      <form role="search" onSubmit={(e) => { e.preventDefault(); enviar(); }}>
        <label htmlFor="busca-tuss">Código TUSS (8 dígitos) ou palavras do termo</label>
        <input id="busca-tuss" className="campo__entrada" value={texto} onChange={(e) => setTexto(e.target.value)} autoFocus />
        <Botao variante="primario" type="submit">Buscar</Botao>
      </form>
      {alvo === "" && <p>Digite um código ou parte do nome do procedimento da TUSS. A busca por código funciona mesmo sem a tabela TUSS baixada; a busca por palavras precisa dela.</p>}
      {q.isError && <EstadoErro mensagem={q.error instanceof Error ? q.error.message : String(q.error)} aoTentar={() => void q.refetch()} />}
      {alvo !== "" && q.isPending && <Carregando rotulo="Consultando a TUSS" />}
      {q.data && (
        <>
          {!q.data.planilha_instalada && (
            <p role="note">A tabela TUSS ainda não foi baixada neste computador: aparecem só os códigos do mapa, sem o termo. Para baixar, abra Conferir › Revisar TUSS × SIGTAP.</p>
          )}
          {q.data.linhas.length === 0 ? (
            <p>Nada encontrado para “{alvo}”.</p>
          ) : (
            <>
              <p>{q.data.total} {q.data.total === 1 ? "item" : "itens"}{q.data.total > q.data.linhas.length ? `; mostrando os ${q.data.linhas.length} primeiros. Refine a busca.` : "."}</p>
              <ul aria-label="Itens TUSS">
                {q.data.linhas.map((l) => (
                  <li key={l.codigo} className="tuss-item">
                    <h2><span className="num">{l.codigo}</span> {l.termo || <span className="ficha-itens__sem">termo indisponível</span>}</h2>
                    {l.fora_da_versao && <p className="tuss-par__aviso">Este código está {AVISO_FORA_DA_VERSAO}.</p>}
                    {l.pares.length > 0 ? (
                      <ul aria-label={`Procedimentos SIGTAP ligados a ${l.codigo}`}>
                        {l.pares.map((p) => (
                          <li key={p.sigtap} className="tuss-par">
                            <span className="num">{mascararProcedimento(p.sigtap)}</span>
                            <span>{p.nome ?? <span className="ficha-itens__sem">sem nome vigente no SIGTAP carregado</span>}</span>
                            <DetalheDoPar origem={p.origem} grau={p.grau} data={p.data} />
                            <Botao variante="discreto" aria-label={`Abrir a ficha ${p.sigtap}`} onPress={() => ir("consultar", p.sigtap)}>ficha</Botao>
                          </li>
                        ))}
                      </ul>
                    ) : l.situacao === "sem-equivalente" ? (
                      <p>Marcado como sem equivalente no SIGTAP{l.marca ? ` (${l.marca[0]}, ${l.marca[1]})` : ""}.</p>
                    ) : (
                      <p>Sem par no mapa ainda (pendente de revisão). Isso não significa que não exista equivalente.</p>
                    )}
                  </li>
                ))}
              </ul>
            </>
          )}
        </>
      )}
    </div>
  );
}
