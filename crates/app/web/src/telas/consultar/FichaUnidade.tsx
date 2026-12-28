import { useAptidaoDoProcedimento } from "../../dados/consultar";

const nomeDe = (t: { nome: string; cnes: string }) => (t.nome.trim() ? t.nome : `CNES ${t.cnes}`);

/** "A sua unidade pode cobrar?": o que o núcleo já calcula pelo CNES, com os terceiros contratados. Sem unidade ou CNES, não aparece. */
export function FichaUnidade({ codigo }: { codigo: string }) {
  const q = useAptidaoDoProcedimento(codigo);
  const a = q.data;
  if (!a) return null;
  const porTerceiro = (a.terceiros ?? []).filter((t) => t.apta);
  const situacao = a.apta
    ? "A sua unidade está habilitada"
    : porTerceiro.length > 0
      ? "Apta por terceiro contratado"
      : "A sua unidade não atende às exigências";
  return (
    <section aria-label="A sua unidade" className="ficha-bloco ficha-unidade">
      <h2>A sua unidade</h2>
      <p><strong>{situacao}</strong></p>
      {!a.apta && porTerceiro.length > 0 && (
        <p>{porTerceiro.map(nomeDe).join(", ")} (confirme o contrato).</p>
      )}
      {!a.apta && a.motivos.length > 0 && (
        <ul aria-label="O que falta na sua unidade">{a.motivos.map((m) => <li key={m}>{m}</li>)}</ul>
      )}
      {!a.apta && (a.terceiros ?? []).length > 0 && porTerceiro.length === 0 && (
        <p className="ficha-unidade__nota">Nenhum dos terceiros contratados atende a este procedimento.</p>
      )}
      {a.avisos.map((v) => <p key={v} className="ficha-unidade__nota" role="note">{v}</p>)}
      {!a.regra_confirmada && (
        <p className="ficha-unidade__nota" role="note">Regra de aptidão ainda não confirmada com rejeição real: foi montada a partir das exigências da tabela e do cadastro do CNES. Confira antes de decidir.</p>
      )}
    </section>
  );
}
