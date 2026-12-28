import { useCallback, useEffect, useState } from "react";
import { conferirTiss, escolherArquivoTiss, escolherPastaXsd, escolherZipXsd, salvarRelatorio, tissXsdBaixar, tissXsdEstado, tissXsdImportar } from "../../api/comandos";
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
  const [ocupadoXsd, setOcupadoXsd] = useState(false);
  const [erroXsd, setErroXsd] = useState<string | null>(null);
  const [lendo, setLendo] = useState(false);
  const [erro, setErro] = useState<string | null>(null);
  const [res, setRes] = useState<ResultadoDaConferenciaTiss | null>(null);

  const atualizarXsd = useCallback(async () => {
    try { setXsd(await tissXsdEstado()); } catch (e) { setErroXsd(texto(e)); }
  }, []);
  useEffect(() => { void atualizarXsd(); }, [atualizarXsd]);

  async function instalar(acao: () => Promise<EstadoDosXsd | null>, ok: string) {
    setErroXsd(null);
    setOcupadoXsd(true);
    try {
      const novo = await acao();
      if (novo) { setXsd(novo); avisar(ok, "ok"); }
    } catch (e) {
      setErroXsd(texto(e));
    } finally {
      setOcupadoXsd(false);
    }
  }
  const baixar = () => instalar(() => tissXsdBaixar(), "XSD do padrão TISS instalados.");
  const importarZip = () => instalar(async () => { const c = await escolherZipXsd(); return c ? tissXsdImportar(c) : null; }, "XSD do padrão TISS instalados.");
  const importarPasta = () => instalar(async () => { const c = await escolherPastaXsd(); return c ? tissXsdImportar(c) : null; }, "XSD do padrão TISS instalados.");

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
        Confere o XML TISS antes de enviar à operadora. Só confere e orienta; não envia nada.
      </p>

      <section className="conf__xsd" aria-label="XSD oficiais da ANS">
        <h2 className="conf__subtitulo">XSD oficiais da ANS</h2>
        {xsd?.instalado ? (
          <p role="status">Instalados: padrão {xsd.versao}.</p>
        ) : (
          <p role="status">Não instalados: a conferência não valida contra o XSD (regra TIS-010).</p>
        )}
        <div className="conf__acoes">
          <Botao variante={xsd?.instalado ? undefined : "primario"} onPress={() => void baixar()} carregando={ocupadoXsd}>
            {xsd?.instalado ? "Baixar de novo da ANS" : "Baixar da ANS"}
          </Botao>
          <Botao onPress={() => void importarZip()} isDisabled={ocupadoXsd}>Importar ZIP…</Botao>
          <Botao onPress={() => void importarPasta()} isDisabled={ocupadoXsd}>Importar pasta…</Botao>
        </div>
        <AvisoDeLimite>
          Se o portal da ANS recusar o download automático, baixe o ZIP do Componente de Comunicação no navegador e use "Importar ZIP…".
        </AvisoDeLimite>
        {erroXsd && <div className="estado estado--erro" role="alert"><p className="estado__texto">{erroXsd}</p></div>}
      </section>

      <div className="conf__acoes">
        <Botao variante="primario" onPress={() => void escolher()} carregando={lendo}>{res ? "Conferir outro XML" : "Escolher XML…"}</Botao>
        {res && <Botao onPress={() => void salvar()}>Salvar relatório (.txt)</Botao>}
      </div>
      <AvisoDeLimite>O XML é lido só neste computador. O relatório mostra regra, linha e caminho de elementos, nunca o valor de um campo nem dado de paciente.</AvisoDeLimite>

      {erro && <div className="estado estado--erro" role="alert"><p className="estado__texto">{erro}</p></div>}
      {lendo && <Carregando rotulo="Conferindo o XML" />}
      {!lendo && !res && !erro && (
        <EstadoVazio titulo="Nenhum XML conferido ainda" descricao="Escolha o arquivo XML TISS gerado pelo seu sistema." />
      )}
      {res && !lendo && (
        <RelatorioDeAchados key={`${res.arquivo}|${res.tamanho_bytes}`} relatorio={res.relatorio} avisos={res.aviso_xsd ? <AvisoDeLimite>{res.aviso_xsd}</AvisoDeLimite> : null} />
      )}
      {res?.ligacoes_tuss && !lendo && <LigacoesDoTiss ligacoes={res.ligacoes_tuss} />}
    </div>
  );
}
