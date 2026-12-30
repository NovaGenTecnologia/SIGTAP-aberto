import { useQuery } from "@tanstack/react-query";
import { useId, useState } from "react";
import { tuss20Consultar, tussConsultar } from "../../api/comandos";
import { Botao } from "../../componentes/base/Botao";
import { Carregando, EstadoErro } from "../../componentes/dominio/Estados";
import { ir } from "../../shell/rotas";
import { mascararProcedimento } from "../../util/campos";
import { inteiro } from "../../util/formatos";
import { DetalheDoPar } from "./ParesTuss";
import { AVISO_FORA_DA_VERSAO, ordenarPorProximidade } from "./modelo/tuss";

/** Menor texto que vira busca (o mesmo do campo de Consultar). */
const MINIMO = 2;

/** A busca do campo de Consultar também procura na TUSS (código ou palavras do termo) e na TUSS 20 (medicamentos). */
export function useConsultaTuss(busca: string) {
  const alvo = busca.trim();
  const ligado = alvo.length >= MINIMO;
  const q = useQuery({ queryKey: ["tuss_consultar", alvo], queryFn: () => tussConsultar(alvo), enabled: ligado });
  const med = useQuery({ queryKey: ["tuss20_consultar", alvo], queryFn: () => tuss20Consultar(alvo), enabled: ligado });
  const total = (q.data?.total ?? 0) + (med.data?.total ?? 0);
  return { alvo, q, med, total, carregando: ligado && (q.isPending || med.isPending) };
}
/** Procedimentos que não existem na competência escolhida vão para o fim (o par continua no mapa). */
const vigentesPrimeiro = <T extends { nome?: string | null }>(pares: T[]): T[] => [...pares.filter((p) => p.nome != null), ...pares.filter((p) => p.nome == null)];
type ConsultaTussEstado = ReturnType<typeof useConsultaTuss>;

/** Itens TUSS com os procedimentos SIGTAP ligados (sentido TUSS → SIGTAP), mais os medicamentos da TUSS 20. */
export function CorpoTuss({ alvo, q, med }: Pick<ConsultaTussEstado, "alvo" | "q" | "med">) {
  return (
    <div className="consultar-tuss">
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
                        {vigentesPrimeiro(ordenarPorProximidade(l.pares)).map((p) => (
                          <li key={p.sigtap} className="tuss-par">
                            <span className="num">{mascararProcedimento(p.sigtap)}</span>
                            <span>{p.nome ?? <span className="ficha-itens__sem">não existe nesta competência (o par vale em outras)</span>}</span>
                            <DetalheDoPar origem={p.origem} grau={p.grau} data={p.data} />
                            {p.nome != null && <Botao variante="discreto" aria-label={`Abrir a ficha ${p.sigtap}`} onPress={() => ir("consultar", p.sigtap)}>ficha</Botao>}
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

/** Barra recolhida "TUSS · 3 itens" (mesmo desenho do Apoio); abre sozinha quando a busca não achou procedimento. */
export function TussRecolhido({ busca, inicialmenteAberto = false }: { busca: string; inicialmenteAberto?: boolean }) {
  const t = useConsultaTuss(busca);
  const [aberto, setAberto] = useState(inicialmenteAberto);
  const id = useId();
  if (t.total === 0 && !t.q.isError) return null;
  return (
    <section className="apoio-recolhido" aria-label="TUSS">
      <button type="button" className="apoio-recolhido__barra" aria-expanded={aberto} aria-controls={id} onClick={() => setAberto((a) => !a)}>
        <span className="apoio-recolhido__titulo">TUSS</span>{" "}
        <span>{`· ${inteiro(t.total)} ${t.total === 1 ? "item" : "itens"}`}</span>
        <span className="apoio-recolhido__seta" aria-hidden="true">{aberto ? "▾" : "▸"}</span>
      </button>
      {aberto && <div id={id} className="apoio-recolhido__conteudo"><CorpoTuss alvo={t.alvo} q={t.q} med={t.med} /></div>}
    </section>
  );
}

/** Corpo da TUSS para a busca `busca` (usado nos testes e onde não há barra). */
export function ConsultarTuss({ busca }: { busca: string }) {
  const t = useConsultaTuss(busca);
  return <CorpoTuss alvo={t.alvo} q={t.q} med={t.med} />;
}
