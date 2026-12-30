import { useCallback, useEffect, useState } from "react";
import { escolherPlanilhaTuss, tussBaixar, tussEstado, tussImportar } from "../../api/comandos";
import type { EstadoTuss } from "../../api/tipos";
import { useAvisos } from "../../componentes/base/Avisos";
import { Botao } from "../../componentes/base/Botao";
import { CampoTexto } from "../../componentes/base/CampoTexto";
import { AvisoDeLimite } from "../../componentes/dominio/AvisoDeLimite";
import { Colaborar } from "./Colaborar";
import { textoDoErro } from "../../util/erros";
import { Tuss20 } from "./Tuss20";
import "../telas.css";
import "../conferir/conferir.css";

const texto = (e: unknown) => textoDoErro(e, "Não foi possível concluir esta operação.");

export function AbaTuss() {
  const { avisar } = useAvisos();
  const [estado, setEstado] = useState<EstadoTuss | null>(null);
  const [erro, setErro] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const [endereco, setEndereco] = useState("");

  const atualizar = useCallback(async () => {
    try { setEstado(await tussEstado()); setErro(null); } catch (e) { setErro(texto(e)); }
  }, []);
  useEffect(() => { void atualizar(); }, [atualizar]);

  const instalada = estado?.planilha_instalada === true && !estado.erro;
  const r = estado?.resumo;

  async function instalar(acao: () => Promise<{ vigentes: number } | null>) {
    setErro(null);
    setOcupado(true);
    try {
      const res = await acao();
      if (res) { avisar(`Tabela TUSS 22 instalada: ${res.vigentes} códigos vigentes.`, "ok"); await atualizar(); }
    } catch (e) {
      setErro(texto(e));
    } finally {
      setOcupado(false);
    }
  }
  const baixar = () => instalar(() => tussBaixar(endereco.trim() || undefined));
  const importar = () => instalar(async () => { const c = await escolherPlanilhaTuss(); return c ? tussImportar(c) : null; });

  return (
    <div className="dados__aba">
      <section className="conf__xsd" aria-label="Tabela TUSS">
        <h2 className="conf__subtitulo">Tabela TUSS 22 da ANS</h2>
        {instalada ? (
          <p role="status">
            Instalada ({estado?.fonte ? `${estado.fonte.origem}, ${estado.fonte.data}` : "origem não registrada"}).
            {r && ` ${r.vigentes} códigos vigentes: ${r.mapeados} com par, ${r.sem_equivalente} sem equivalente, ${r.pendentes} pendentes.`}
          </p>
        ) : (
          <p role="status">Não instalada. Baixe da ANS ou importe a planilha "TUSS 22 - Procedimentos e eventos em saúde".</p>
        )}
        <CampoTexto rotulo="Endereço na ANS (opcional)" descricao="Link do ZIP ou da página da TUSS. Vazio: o mais novo." value={endereco} onChange={setEndereco} />
        <div className="conf__acoes">
          <Botao variante={instalada ? undefined : "primario"} onPress={() => void baixar()} carregando={ocupado}>
            {instalada ? "Download de novo" : "Download"}
          </Botao>
          <Botao onPress={() => void importar()} isDisabled={ocupado}>Importar planilha…</Botao>
        </div>
        <AvisoDeLimite>
          Se o portal da ANS recusar o download automático, baixe no navegador e use "Importar planilha…".
        </AvisoDeLimite>
        {erro && <div className="estado estado--erro" role="alert"><p className="estado__texto">{erro}</p></div>}
      </section>
      <Colaborar />
      <Tuss20 />
    </div>
  );
}
