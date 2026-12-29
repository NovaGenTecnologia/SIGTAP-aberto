import { useCallback, useEffect, useState } from "react";
import { cmedBaixar, cmedEstado } from "../../api/comandos";
import type { EstadoCmed } from "../../api/tipos";
import { Botao } from "../../componentes/base/Botao";
import { textoDoErro } from "../../util/erros";
import { dataDoServidor, inteiro } from "../../util/formatos";
import "../telas.css";
import "../conferir/conferir.css";

export function AbaCmed() {
  const [estado, setEstado] = useState<EstadoCmed | null>(null);
  const [erro, setErro] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);

  const atualizar = useCallback(async () => {
    try { setEstado(await cmedEstado()); setErro(null); } catch (e) { setErro(textoDoErro(e, "Não foi possível ler a lista da CMED.")); }
  }, []);
  useEffect(() => { void atualizar(); }, [atualizar]);

  async function baixar() {
    setErro(null);
    setOcupado(true);
    try { setEstado(await cmedBaixar()); } catch (e) { setErro(textoDoErro(e, "Não foi possível baixar a lista da CMED.")); } finally { setOcupado(false); }
  }

  return (
    <div className="dados__aba">
      <section className="conf__xsd" aria-label="Preços de medicamentos">
        <h2 className="conf__subtitulo">Preços de medicamentos (CMED, Anvisa)</h2>
        {estado?.instalada ? (
          <p role="status">
            {inteiro(estado.apresentacoes ?? 0)} apresentações
            {estado.modificado_em ? `, lista de ${dataDoServidor(estado.modificado_em)}` : estado.obtido_em ? `, baixada em ${dataDoServidor(estado.obtido_em)}` : ""}.
          </p>
        ) : (
          <p role="status">Não instalada.</p>
        )}
        <p>Preço máximo regulado (fábrica e venda ao governo), não o valor pago pelo SUS.</p>
        <div className="conf__acoes">
          <Botao variante={estado?.instalada ? undefined : "primario"} onPress={() => void baixar()} carregando={ocupado}>
            {estado?.instalada ? "Download de novo" : "Download"}
          </Botao>
        </div>
        {(erro || estado?.erro) && <div className="estado estado--erro" role="alert"><p className="estado__texto">{erro ?? estado?.erro}</p></div>}
      </section>
    </div>
  );
}
