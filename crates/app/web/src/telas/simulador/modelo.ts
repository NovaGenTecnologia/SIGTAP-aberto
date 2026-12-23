import type { EntradaDeSimulacao, Planilha, Simulacao } from "../../api/tipos";
import { rotuloCompetencia } from "../../util/formatos";

export interface LeituraDoTexto { entradas: EntradaDeSimulacao[]; erros: string[] }

/** Lê uma linha por procedimento: código (com ou sem máscara) e quantidade, separados por espaço, `:`, `;`, `,` ou tabulação. */
export function lerEntradas(texto: string): LeituraDoTexto {
  const entradas: EntradaDeSimulacao[] = [];
  const erros: string[] = [];
  texto.split(/\r?\n/).forEach((bruta, i) => {
    const linha = bruta.trim();
    if (!linha) return;
    const partes = linha.split(/[\s:;,]+/).filter(Boolean);
    const codigo = (partes[0] ?? "").replace(/[.\-]/g, "");
    const quantidade = partes[1] ?? "";
    if (partes.length !== 2 || !/^\d{10}$/.test(codigo) || !/^\d+$/.test(quantidade) || Number(quantidade) < 1 || !Number.isSafeInteger(Number(quantidade))) {
      erros.push(`Linha ${i + 1}: use o código de 10 dígitos e a quantidade inteira (1 ou mais), como em 0301010072 10.`);
      return;
    }
    entradas.push({ codigo, quantidade: Number(quantidade) });
  });
  return { entradas, erros };
}

const reaisNumero = (centavos: number) => centavos / 100;

/** Planilha da simulação: itens, totais por financiamento e avisos. Valores em reais. */
export function planilhaDaSimulacao(s: Simulacao): Planilha {
  return {
    titulo: `Simulação de produção ${rotuloCompetencia(s.competencia)}`,
    abas: [
      {
        nome: "Itens",
        colunas: ["Procedimento", "Nome", "Quantidade", "SA unitário (R$)", "SH unitário (R$)", "SP unitário (R$)", "SA (R$)", "SH (R$)", "SP (R$)", "Hospitalar SH+SP (R$)", "Financiamento", "Avisos (regras não confirmadas)"],
        linhas: s.itens.map((i) => [i.codigo, i.nome, i.quantidade, reaisNumero(i.sa_unitario), reaisNumero(i.sh_unitario), reaisNumero(i.sp_unitario),
          reaisNumero(i.sa), reaisNumero(i.sh), reaisNumero(i.sp), reaisNumero(i.hospitalar), i.financiamento, i.avisos.join(" | ")]),
      },
      {
        nome: "Por financiamento", colunas: ["Financiamento", "Ambulatorial SA (R$)", "Hospitalar SH+SP (R$)"],
        linhas: [...new Set([...Object.keys(s.por_financiamento), ...Object.keys(s.por_financiamento_hospitalar ?? {})])].sort()
          .map((f) => [f || "(sem financiamento)", reaisNumero(s.por_financiamento[f] ?? 0), reaisNumero((s.por_financiamento_hospitalar ?? {})[f] ?? 0)]),
      },
      {
        nome: "Resumo", colunas: ["Item", "Valor"],
        linhas: [
          ["Competência", rotuloCompetencia(s.competencia)],
          ["Total ambulatorial SA (R$)", reaisNumero(s.total_ambulatorial)],
          ["Total hospitalar SH+SP (R$)", reaisNumero(s.total_hospitalar)],
          ["Não encontrados na competência", s.nao_encontrados.join(", ")],
          ["Pares incompatíveis (regra não confirmada)", s.incompativeis.map((p) => `${p.a} × ${p.b}`).join(", ")],
          ["Aviso", s.aviso],
        ],
      },
    ],
  };
}
