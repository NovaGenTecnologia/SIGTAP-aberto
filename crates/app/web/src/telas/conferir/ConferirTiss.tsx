import { useCallback, useEffect, useState } from "react";
import { conferirTiss, escolherArquivoTiss, salvarRelatorio, tissXsdEstado } from "../../api/comandos";
import type { EstadoDosXsd, ResultadoDaConferenciaTiss } from "../../api/tipos";
import { useAvisos } from "../../componentes/base/Avisos";
import { Botao } from "../../componentes/base/Botao";
import { AvisoDeLimite } from "../../componentes/dominio/AvisoDeLimite";
import { Carregando, EstadoVazio } from "../../componentes/dominio/Estados";
import { SeloDeConfianca } from "../../componentes/dominio/SeloDeConfianca";
import { nomeDoRelatorio } from "./modelo";
import { LigacoesDoTiss } from "./LigacoesDoTiss";
import { RelatorioDeAchados } from "./RelatorioDeAchados";
import "../telas.css";
import "./conferir.css";
import { textoDoErro } from "../../util/erros";

const texto = (e: unknown) => textoDoErro(e, "Não foi possível concluir esta operação.");

export function ConferirTiss() {
  const { avisar } = useAvisos();
  const [xsd, setXsd] = useState<EstadoDosXsd | null>(null);
  const [lendo, setLendo] = useState(false);
  const [erro, setErro] = useState<string | null>(null);
  const [res, setRes] = useState<ResultadoDaConferenciaTiss | null>(null);

  const atualizarXsd = useCallback(async () => {
    try { setXsd(await tissXsdEstado()); } catch { /* sem estado: a conferência segue sem o aviso */ }
  }, []);
  useEffect(() => { void atualizarXsd(); }, [atualizarXsd]);

  async function escolher() {
    setErro(null);
    try {
      const caminho = await escolherArquivoTiss();
      if (!caminho) return;
      setLendo(true);
      setRes(await conferirTiss(caminho));
    } catch (e) {
      setErro(texto(e));
    } finally {
      setLendo(false);
    }
  }

  async function salvar() {
    if (!res) return;
    try {
      const destino = await salvarRelatorio(nomeDoRelatorio("tiss", null), res.ligacoes_tuss?.texto ? `${res.texto}\n${res.ligacoes_tuss.texto}` : res.texto);
      if (destino) avisar(`Relatório salvo em ${destino}`, "ok");
    } catch (e) {
      avisar(texto(e), "erro");
    }
  }

  return (
    <div className="tela conf">
      <div className="conf__cabeca">
        <SeloDeConfianca estado="nao-confirmada" />
        <span className="conf__nota">Cada regra só passa a confirmada depois de provada com arquivo rejeitado e retorno oficial.</span>
      </div>
      <p className="conf__lead">
        Confere o XML TISS antes de enviar à operadora.
      </p>

      <p role="status" className="conf__nota">
        {xsd?.instalado ? `XSD instalados: padrão ${xsd.versao}.` : "XSD não instalados: a conferência não valida contra o XSD (regra TIS-010). Baixe em Dados > TISS."}
      </p>

      <div className="conf__acoes">
        <Botao variante="primario" onPress={() => void escolher()} carregando={lendo}>{res ? "Conferir outro XML" : "Escolher XML…"}</Botao>
        {res && <Botao onPress={() => void salvar()}>Salvar relatório (.txt)</Botao>}
      </div>

      {erro && <div className="estado estado--erro" role="alert"><p className="estado__texto">{erro}</p></div>}
      {lendo && <Carregando rotulo="Conferindo o XML" />}
      {!lendo && !res && !erro && (
        <EstadoVazio titulo="Nenhum XML conferido ainda" descricao="Escolha o arquivo XML TISS gerado pelo seu sistema." />
      )}
      {res && !lendo && (
        <RelatorioDeAchados key={`${res.arquivo}|${res.tamanho_bytes}`} relatorio={res.relatorio} arquivo={res.arquivo} avisos={res.aviso_xsd ? <AvisoDeLimite>{res.aviso_xsd}</AvisoDeLimite> : null} />
      )}
      {res?.ligacoes_tuss && !lendo && <LigacoesDoTiss ligacoes={res.ligacoes_tuss} />}
    </div>
  );
}
