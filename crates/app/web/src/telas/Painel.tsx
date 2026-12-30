import { CabecalhoDePagina } from "../componentes/dominio/CabecalhoDePagina";
import { useContext, useEffect } from "react";
import { Progresso } from "../componentes/base/Progresso";
import { porcentagemDe } from "../componentes/dominio/PainelDeTarefa";
import { ContextoDeTarefas } from "../dados/tarefas";
import { EstadoErro, EstadoVazio, CarregandoComEspera } from "../componentes/dominio/Estados";
import { useUnidades } from "../dados/consultas";
import { useImpacto, usePainel } from "../dados/painel";
import { useSessao } from "../shell/sessao";
import { pedirEscolhaDeUnidade } from "../shell/EscolherUnidade";
import { ir, lerUnidade, useRota } from "../shell/rotas";
import { rotuloCompetencia } from "../util/formatos";
import { AreasDaUnidade } from "./painel/AreasDaUnidade";
import { AvisoDeMudancas } from "./painel/AvisoDeMudancas";
import { DeOndeVem } from "./painel/DeOndeVem";
import { FaltaParaOPainel } from "./painel/FaltaParaOPainel";
import { definirOrigem } from "./painel/origemDaPendencia";
import { Pendencias } from "./painel/Pendencias";
import { Resumo } from "./painel/Resumo";
import { Unidade } from "./Unidade";
import "./painel/painel.css";
import { textoDoErro } from "../util/erros";

const texto = (e: unknown) => textoDoErro(e, "Não foi possível ler o painel.");

/** O Painel e, sob ele, as subtelas da unidade (`#/painel/cadastro`, `#/painel/aptidao`, `#/painel/producao`). */
export function Painel() {
  const { resto } = useRota();
  const tela = lerUnidade(resto);
  return tela.tela === "painel" ? <PainelInicial /> : <Unidade tela={tela} />;
}

function PainelInicial() {
  const producaoBaixando = useContext(ContextoDeTarefas)?.tarefas.producao;
  const { competencia } = useSessao();
  const unidades = useUnidades();
  const minha = unidades.data?.minha ?? null;
  const painel = usePainel(competencia ?? undefined);
  const dados = painel.data?.disponivel ? painel.data : null;
  const impacto = useImpacto(undefined, competencia ?? undefined, dados !== null);

  useEffect(() => definirOrigem(null), []);

  const semUnidade = unidades.data !== undefined && !minha;
  const nomeDaUnidade = minha ? `${minha.nome.trim() || `CNES ${minha.cnes}`} (${minha.uf})` : null;
  return (
    <div className="painel">
      <CabecalhoDePagina titulo="Painel" contexto={semUnidade ? undefined : dados ? <>
          {nomeDaUnidade && <span>{nomeDaUnidade} · </span>}
          Produção completa até SIA {rotuloCompetencia(dados.fontes.producao_sia_ate ?? "")} · SIH {rotuloCompetencia(dados.fontes.producao_sih_ate ?? "")}{" "}
          <DeOndeVem titulo="Produção do painel" linhas={[
            { rotulo: "Produção", texto: "SIA e SIH da unidade, só meses completos" },
            { rotulo: "Tabela", texto: `SIGTAP ${rotuloCompetencia(dados.fontes.sigtap)}` },
            { rotulo: "Cadastro", texto: "CNES da unidade" },
          ]} />
        </> : nomeDaUnidade ?? undefined} />
      {semUnidade && (
        <>
          <div className="painel__cartao">
            <EstadoVazio titulo="Nenhuma unidade escolhida" descricao="Escolha a sua unidade para ver pendências, produção e aptidão."
              acao={{ rotulo: "Escolher unidade", aoAcionar: pedirEscolhaDeUnidade }} />
          </div>
          <FaltaParaOPainel />
        </>
      )}

      {!semUnidade && painel.isPending && <CarregandoComEspera rotulo="Calculando o painel da unidade. A primeira abertura demora." />}
      {!semUnidade && painel.isError && <EstadoErro mensagem={texto(painel.error)} aoTentar={() => void painel.refetch()} />}
      {!semUnidade && painel.data && !painel.data.disponivel && (
        <>
          <div className="painel__cartao">
            {producaoBaixando?.ativa ? (
              <div role="status" aria-label="Download da produção em andamento">
                <h2>Baixando a produção</h2>
                <Progresso rotulo="Download da produção" valor={porcentagemDe(producaoBaixando.progresso)} />
                <p>{[producaoBaixando.progresso?.resumo, porcentagemDe(producaoBaixando.progresso) !== undefined ? `${porcentagemDe(producaoBaixando.progresso)}%` : ""].filter(Boolean).join(" · ") || "Preparando o download."}</p>
              </div>
            ) : (
              <EstadoVazio titulo="Sem produção, não há valores nem pendências" descricao={painel.data.mensagem}
                acao={{ rotulo: "Baixar produção", aoAcionar: () => ir("dados") }} />
            )}
          </div>
        </>
      )}
      {!semUnidade && dados && (
        <>
          <Resumo painel={dados} />
          <AvisoDeMudancas impacto={impacto.data} />
          <section className="painel__areas" aria-labelledby="painel-areas">
            <h2 id="painel-areas" className="painel__secao">Áreas da unidade</h2>
            <AreasDaUnidade painel={dados} competencia={competencia ?? undefined} />
          </section>
          <section className="painel__principal" aria-labelledby="painel-pendencias">
            <h2 id="painel-pendencias" className="painel__secao">
              O que fazer agora <span className="painel__secao-sub">ordenado pelo valor envolvido</span>
            </h2>
            <Pendencias itens={dados.pendencias} />
          </section>
        </>
      )}
    </div>
  );
}
