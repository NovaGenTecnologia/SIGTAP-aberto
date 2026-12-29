import { useCallback, useEffect, useState } from "react";
import { tuss20Baixar, tuss20Estado } from "../../api/comandos";
import type { Tuss20Estado } from "../../api/tipos";
import { useAvisos } from "../../componentes/base/Avisos";
import { Botao } from "../../componentes/base/Botao";
import { textoDoErro } from "../../util/erros";
import "../telas.css";
import "../conferir/conferir.css";

/** TUSS 20 (medicamentos): vem do mesmo ZIP da ANS da TUSS 22 e liga os medicamentos do SIGTAP. */
export function Tuss20() {
  const { avisar } = useAvisos();
  const [estado, setEstado] = useState<Tuss20Estado | null>(null);
  const [erro, setErro] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);

  const atualizar = useCallback(async () => {
    try { setEstado(await tuss20Estado()); } catch (e) { setErro(textoDoErro(e, "Não foi possível ler o estado da TUSS 20.")); }
  }, []);
  useEffect(() => { void atualizar(); }, [atualizar]);

  async function baixar() {
    setErro(null);
    setOcupado(true);
    try {
      const r = await tuss20Baixar();
      if (r) avisar(`Tabela TUSS 20 instalada: ${r.apresentacoes} apresentações.`, "ok");
      await atualizar();
    } catch (e) {
      setErro(textoDoErro(e, "Não foi possível baixar a TUSS 20."));
    } finally {
      setOcupado(false);
    }
  }

  const instalada = estado?.planilha_instalada === true;
  return (
    <section className="conf__xsd" aria-label="Tabela TUSS 20">
      <h2 className="conf__subtitulo">Tabela TUSS 20 da ANS (medicamentos)</h2>
      <p role="status">
        {instalada
          ? `Instalada (${estado?.fonte ? `${estado.fonte.origem}, ${estado.fonte.data}` : "origem não registrada"}).`
          : "Não instalada. Liga os medicamentos do SIGTAP às apresentações da TUSS."}
      </p>
      <div className="conf__acoes">
        <Botao variante={instalada ? undefined : "primario"} aria-label="Download da TUSS 20" onPress={() => void baixar()} carregando={ocupado}>
          {instalada ? "Download de novo" : "Download"}
        </Botao>
      </div>
      {erro && <div className="estado estado--erro" role="alert"><p className="estado__texto">{erro}</p></div>}
    </section>
  );
}
