import { useCallback, useEffect, useState } from "react";
import { escolherPastaXsd, escolherZipXsd, tissXsdBaixar, tissXsdEstado, tissXsdImportar } from "../../api/comandos";
import type { EstadoDosXsd } from "../../api/tipos";
import { useAvisos } from "../../componentes/base/Avisos";
import { Botao } from "../../componentes/base/Botao";
import { AvisoDeLimite } from "../../componentes/dominio/AvisoDeLimite";
import { textoDoErro } from "../../util/erros";
import "../telas.css";
import "../conferir/conferir.css";

const texto = (e: unknown) => textoDoErro(e, "Não foi possível concluir esta operação.");

export function AbaTiss() {
  const { avisar } = useAvisos();
  const [xsd, setXsd] = useState<EstadoDosXsd | null>(null);
  const [ocupadoXsd, setOcupadoXsd] = useState(false);
  const [erroXsd, setErroXsd] = useState<string | null>(null);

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

  return (
    <div className="dados__aba">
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
    </div>
  );
}
