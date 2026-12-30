import { CabecalhoDePagina } from "../../componentes/dominio/CabecalhoDePagina";
import { useQuery } from "@tanstack/react-query";
import { useEffect, useState } from "react";
import { tuss20Consultar, tussConsultar } from "../../api/comandos";
import { Botao } from "../../componentes/base/Botao";
import { Carregando, EstadoErro } from "../../componentes/dominio/Estados";
import { ir } from "../../shell/rotas";
import { mascararProcedimento } from "../../util/campos";
import { DetalheDoPar } from "./ParesTuss";
import { AVISO_FORA_DA_VERSAO, ordenarPorProximidade } from "./modelo/tuss";

/** Consulta de itens TUSS (código ou palavras do termo) com os procedimentos SIGTAP ligados (sentido TUSS → SIGTAP). */
export function ConsultarTuss({ busca }: { busca: string }) {
  const [texto, setTexto] = useState(busca);
  useEffect(() => setTexto(busca), [busca]);
  const alvo = busca.trim();
  const q = useQuery({ queryKey: ["tuss_consultar", alvo], queryFn: () => tussConsultar(alvo), enabled: alvo !== "" });
  const med = useQuery({ queryKey: ["tuss20_consultar", alvo], queryFn: () => tuss20Consultar(alvo), enabled: alvo !== "" });
  const enviar = () => ir("consultar", "tuss", ...(texto.trim() ? [texto.trim()] : []));
  return (
    <div className="consultar consultar-tuss">
      <CabecalhoDePagina titulo="Consultar item TUSS" acoes={<Botao variante="discreto" onPress={() => ir("consultar")}>Voltar para Consultar</Botao>} />
      <form role="search" onSubmit={(e) => { e.preventDefault(); enviar(); }}>
        <label htmlFor="busca-tuss">Código TUSS (8 dígitos) ou palavras do termo</label>
        <input id="busca-tuss" className="campo__entrada" value={texto} onChange={(e) => setTexto(e.target.value)} autoFocus />
        <Botao variante="primario" type="submit">Buscar</Botao>
      </form>
      {alvo === "" && <p>Digite um código ou parte do nome do procedimento da TUSS.</p>}
      {q.isError && <EstadoErro mensagem={q.error instanceof Error ? q.error.message : String(q.error)} aoTentar={() => void q.refetch()} />}
      {alvo !== "" && q.isPending && <Carregando rotulo="Consultando a TUSS" />}
      {q.data && (
        <>
          {!q.data.planilha_instalada && (
            <p role="note">Tabela TUSS não baixada: aparecem só os códigos do mapa, sem o termo. Baixe em Conferir › Revisar TUSS × SIGTAP.</p>
          )}
          {q.data.linhas.length === 0 ? (
            (med.data?.linhas?.length ?? 0) > 0 ? null : <p>Nada encontrado para “{alvo}”.</p>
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
                        {ordenarPorProximidade(l.pares).map((p) => (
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
                      <p>Sem par no mapa (pendente de revisão).</p>
                    )}
                  </li>
                ))}
              </ul>
            </>
          )}
        </>
      )}
      {med.data?.linhas && med.data.linhas.length > 0 && (
        <section aria-labelledby="tuss20-itens">
          <h2 id="tuss20-itens">Medicamentos da TUSS 20</h2>
          <p>
            {med.data.total} {med.data.total === 1 ? "apresentação" : "apresentações"}
            {(med.data.total ?? 0) > med.data.linhas.length ? `; mostrando as ${med.data.linhas.length} primeiras. Refine a busca.` : "."}{" "}
            Ligações com o SIGTAP não confirmadas.
          </p>
          <ul aria-label="Apresentações da TUSS 20">
            {med.data.linhas.map((l) => (
              <li key={l.codigo} className="tuss-item">
                <h3><span className="num">{l.codigo}</span> {l.termo} <span>{l.apresentacao}</span> <span>{l.laboratorio}</span></h3>
                {l.sigtap.length > 0 ? (
                  <ul aria-label={`Procedimentos SIGTAP ligados a ${l.codigo}`}>
                    {l.sigtap.map((p) => (
                      <li key={p.sigtap} className="tuss-par">
                        <span className="num">{mascararProcedimento(p.sigtap)}</span>
                        <span>{p.nome}</span>
                        <Botao variante="discreto" aria-label={`Abrir a ficha ${p.sigtap}`} onPress={() => ir("consultar", p.sigtap)}>ficha</Botao>
                      </li>
                    ))}
                  </ul>
                ) : (
                  <p>{med.data.sigtap_carregado ? "Nenhum item do SIGTAP ligado." : "SIGTAP não carregado."}</p>
                )}
              </li>
            ))}
          </ul>
        </section>
      )}
    </div>
  );
}
