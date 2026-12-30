import type { MarcadorDeAptidao } from "../../api/comandos";

const TEXTOS: Record<MarcadorDeAptidao, { curto: string; longo: string; classe: string }> = {
  apta: { curto: "Apta", longo: "A sua unidade tem as exigências deste procedimento", classe: "consultar__chip--producao" },
  ressalva: { curto: "Com ressalva", longo: "A sua unidade atende parte das exigências deste procedimento", classe: "consultar__chip--atencao" },
  nao: { curto: "Não habilitada", longo: "A sua unidade não tem as exigências deste procedimento", classe: "consultar__chip--nao" },
  terceiro: { curto: "Por terceiro", longo: "Apta por um terceiro contratado", classe: "consultar__chip--producao" },
};

/** Aptidão da unidade ativa para o procedimento da linha; sem exigência cadastrada, um traço. */
export function SeloDeAptidao({ marcador }: { marcador: MarcadorDeAptidao | undefined }) {
  if (!marcador) return <span className="consultar__sem-producao" role="img" aria-label="Sem exigência de habilitação" title="Sem exigência de habilitação">—</span>;
  const t = TEXTOS[marcador];
  return <span className={`consultar__chip ${t.classe}`} title={t.longo}><span className="so-leitor">{t.longo}. </span><span aria-hidden="true">{t.curto}</span></span>;
}
