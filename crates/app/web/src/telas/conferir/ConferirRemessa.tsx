import { useState } from "react";
import { conferirArquivo, escolherArquivoRemessa, salvarRelatorio } from "../../api/comandos";
import type { ResultadoDaConferencia } from "../../api/tipos";
import { useAvisos } from "../../componentes/base/Avisos";
import { Botao } from "../../componentes/base/Botao";
import { Selecao } from "../../componentes/base/Selecao";
import { RelatorioDeAchados } from "./RelatorioDeAchados";
import { AvisoDeLimite } from "../../componentes/dominio/AvisoDeLimite";
import { Carregando, EstadoVazio } from "../../componentes/dominio/Estados";
import { SeloDeConfianca } from "../../componentes/dominio/SeloDeConfianca";
import { nomeDoRelatorio } from "./modelo";
import "../telas.css";
import "./conferir.css";

const TIPOS = [{ id: "auto", rotulo: "Reconhecer pelo arquivo" }, { id: "bpa", rotulo: "BPA" }, { id: "apac", rotulo: "APAC" }, { id: "raas", rotulo: "RAAS" }];
const texto = (e: unknown) => (typeof e === "string" ? e : e instanceof Error ? e.message : "Não foi possível conferir o arquivo.");

export function ConferirRemessa() {
  const { avisar } = useAvisos();
  const [tipo, setTipo] = useState<"auto" | "bpa" | "apac" | "raas">("auto");
  const [lendo, setLendo] = useState(false);
  const [erro, setErro] = useState<string | null>(null);
  const [res, setRes] = useState<ResultadoDaConferencia | null>(null);

  async function escolher() {
    setErro(null);
    try {
      const caminho = await escolherArquivoRemessa();
      if (!caminho) return;
      setLendo(true);
      const r = await conferirArquivo(caminho, tipo);
      setRes(r);
    } catch (e) {
      setErro(texto(e));
    } finally {
      setLendo(false);
    }
  }

  async function salvar() {
    if (!res) return;
    try {
      const destino = await salvarRelatorio(nomeDoRelatorio(res.tipo, res.relatorio.competencia), res.texto);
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
        Confere o arquivo de faturamento (BPA, APAC ou RAAS) antes do envio: leiaute, controle, contagens e, com o SIGTAP da competência carregado,
        procedimento, instrumento de registro, CBO, CID, sexo e idade. O programa só confere e orienta; não envia nada.
      </p>
      <div className="conf__acoes">
        <Selecao rotulo="Tipo do arquivo" itens={TIPOS} selectedKey={tipo} onSelectionChange={(k) => setTipo(k as "auto" | "bpa" | "apac" | "raas")} isDisabled={lendo} />
        <Botao variante="primario" onPress={() => void escolher()} carregando={lendo}>{res ? "Conferir outro arquivo" : "Escolher arquivo…"}</Botao>
        {res && <Botao onPress={() => void salvar()}>Salvar relatório (.txt)</Botao>}
      </div>
      <AvisoDeLimite>O arquivo é lido só neste computador. O relatório mostra linha, campo e regra, nunca o conteúdo de um campo nem dado de paciente.</AvisoDeLimite>

      {erro && <div className="estado estado--erro" role="alert"><p className="estado__texto">{erro}</p></div>}
      {lendo && <Carregando rotulo="Conferindo o arquivo" />}
      {!lendo && !res && !erro && (
        <EstadoVazio titulo="Nenhum arquivo conferido ainda" descricao="Escolha o arquivo BPA, APAC ou RAAS gerado pelo seu sistema. A conferência de AIH entra quando o leiaute real do arquivo do hospital for conhecido." />
      )}

      {res && !lendo && (
        <RelatorioDeAchados relatorio={res.relatorio} avisos={<>
          {!res.cruzou_sigtap && (
            <AvisoDeLimite>O cruzamento com o SIGTAP não foi feito: a competência do arquivo não está carregada. Baixe-a em Módulos e dados e confira de novo.</AvisoDeLimite>
          )}
          {res.cruzou_sigtap && res.cruzou_cnes === false && (
            <AvisoDeLimite>O cruzamento com o CNES não foi feito: importe o CNES da UF do estabelecimento em Módulos e dados e confira de novo.</AvisoDeLimite>
          )}
        </>} />
      )}
    </div>
  );
}
