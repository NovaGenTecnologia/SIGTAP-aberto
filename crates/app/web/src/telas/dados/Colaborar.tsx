import { useCallback, useEffect, useState } from "react";
import { tussConsensoBaixar, tussParticiparEnviar, tussParticiparEstado, tussParticiparFila, tussParticiparLigar } from "../../api/comandos";
import type { EstadoParticipacao, FilaParticipacao } from "../../api/tipos";
import { Botao } from "../../componentes/base/Botao";
import { textoDoErro } from "../../util/erros";
import "../conferir/conferir.css";

const texto = (e: unknown) => textoDoErro(e, "Não foi possível concluir esta operação.");

/** Participação na base colaborativa. Não aparece enquanto o programa não traz o endereço do serviço. */
export function Colaborar() {
  const [estado, setEstado] = useState<EstadoParticipacao | null>(null);
  const [fila, setFila] = useState<FilaParticipacao | null>(null);
  const [msg, setMsg] = useState<string | null>(null);
  const [erro, setErro] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);

  const atualizar = useCallback(async () => {
    try { setEstado((await tussParticiparEstado()) ?? null); } catch { setEstado(null); }
  }, []);
  useEffect(() => { void atualizar(); }, [atualizar]);

  if (!estado?.disponivel && !estado?.consenso_publicado) return null;

  async function agir(acao: () => Promise<void>) {
    setErro(null); setMsg(null); setOcupado(true);
    try { await acao(); await atualizar(); } catch (e) { setErro(texto(e)); } finally { setOcupado(false); }
  }
  const consenso = () => agir(async () => {
    const r = await tussConsensoBaixar();
    setMsg(`Consenso da comunidade atualizado: ${r.codigos} código(s).`);
  });
  const alternar = () => agir(async () => { await tussParticiparLigar(!estado.ligado); setFila(null); });
  const ver = () => agir(async () => { setFila(await tussParticiparFila()); });
  const enviar = () => agir(async () => {
    const r = await tussParticiparEnviar();
    setFila(null);
    setMsg(r.aviso ?? (r.enviados > 0 ? `${r.enviados} voto(s) enviado(s).` : "Nada para enviar."));
  });

  return (
    <section className="conf__xsd" aria-label="Base colaborativa">
      <h2 className="conf__subtitulo">Base colaborativa TUSS × SIGTAP</h2>
      {estado.consenso_publicado && (
        <div className="conf__acoes">
          <Botao variante="primario" onPress={() => void consenso()} isDisabled={ocupado}>Download do consenso</Botao>
        </div>
      )}
      {estado.disponivel && <>
      <p>
        {estado.ligado ? "Ligada." : "Desligada."} Se ligar, o programa envia suas correções de pares: código TUSS, código SIGTAP,
        certo ou errado, o dia e um identificador anônimo deste computador. O serviço também vê o endereço de rede da conexão.
      </p>
      <div className="conf__acoes">
        <Botao variante={estado.ligado ? undefined : "primario"} onPress={() => void alternar()} isDisabled={ocupado}>
          {estado.ligado ? "Desligar" : "Ligar"}
        </Botao>
        {estado.ligado && <Botao onPress={() => void ver()} isDisabled={ocupado}>Ver o que será enviado ({estado.pendentes})</Botao>}
        {estado.ligado && <Botao onPress={() => void enviar()} carregando={ocupado}>Enviar agora</Botao>}
      </div>
      </>}
      {fila && (
        <div role="region" aria-label="Fila de envio">
          <p>Identificador anônimo: <code>{fila.chave}</code></p>
          {fila.votos.length === 0 ? <p>Nada na fila.</p> : (
            <ul>{fila.votos.map((v) => <li key={`${v.tuss}-${v.sigtap}`}>{v.tuss} × {v.sigtap}: {v.certo ? "certo" : "errado"}</li>)}</ul>
          )}
        </div>
      )}
      {msg && <p role="status">{msg}</p>}
      {erro && <div className="estado estado--erro" role="alert"><p className="estado__texto">{erro}</p></div>}
    </section>
  );
}
