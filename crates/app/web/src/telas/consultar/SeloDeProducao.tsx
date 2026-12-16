import type { VolumeNaBusca } from "../../api/tipos";
import { inteiro } from "../../util/formatos";

type Disponivel = Extract<VolumeNaBusca, { disponivel: true }>;

/** Texto completo do selo, para leitor de tela e dica: o que foi produzido e em que sistema. */
export function descricaoDoVolume(uf: string, v: Disponivel["itens"][string] | undefined, meses?: { sia: number; sih: number }): string {
  if (!v || (!v.sia && !v.sih)) return `Sem produção em ${uf} nos últimos 12 meses carregados`;
  const partes: string[] = [];
  const de = (n: number | undefined) => (n && n !== 12 ? ` (${n} ${n === 1 ? "mês" : "meses"})` : "");
  if (v.sia) partes.push(`${inteiro(v.sia.quantidade)} aprovados no SIA${de(meses?.sia)}`);
  if (v.sih) partes.push(`${inteiro(v.sih.quantidade)} AIH no SIH${de(meses?.sih)}`);
  return `Produzido em ${uf} nos últimos 12 meses: ${partes.join(" e ")}`;
}

/** Selo "produzido na UF" de uma linha da busca; sem produção, um traço discreto (nunca vazio). */
export function SeloDeProducao({ uf, volume, meses }: { uf: string; volume: Disponivel["itens"][string] | undefined; meses?: { sia: number; sih: number } }) {
  const texto = descricaoDoVolume(uf, volume, meses);
  if (!volume || (!volume.sia && !volume.sih)) {
    return <span className="consultar__sem-producao" role="img" aria-label={texto} title={texto}>—</span>;
  }
  return (
    <span className="consultar__chip consultar__chip--producao" title={texto}>
      <span className="so-leitor">{texto}. </span>
      <span aria-hidden="true">
        {volume.sia && <>SIA {inteiro(volume.sia.quantidade)}</>}
        {volume.sia && volume.sih && " · "}
        {volume.sih && <>SIH {inteiro(volume.sih.quantidade)}</>}
      </span>
    </span>
  );
}
