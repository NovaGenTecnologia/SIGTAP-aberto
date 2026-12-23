import type { AbaDePlanilha, Ficha, ItemProcedimento, LinhaOficial, Planilha } from "../../../api/tipos";
import type { TabelaDaRelacao } from "./tabelaRelacao";
import { nomeDaRelacao } from "./relacoes";

const mascararForma = (f: string) => (f.length === 6 ? `${f.slice(0, 2)}.${f.slice(2, 4)}.${f.slice(4, 6)}` : f);
// O Excel limita o nome da aba a 31 caracteres e barra alguns símbolos.
const nomeDeAba = (t: string) => t.replace(/[\/?*[\]:]/g, " ").trim().slice(0, 31) || "Planilha";

/** Todas as linhas recebidas, não só as que cabem na tela. Valor em reais, código como texto. */
export function planilhaDeProcedimentos(itens: ItemProcedimento[], titulo: string): Planilha {
  return {
    titulo,
    abas: [{
      nome: "Procedimentos",
      colunas: ["Código", "Nome", "Complexidade", "Ambulatorial SA (R$)", "Hospitalar SH+SP (R$)", "Instrumentos", "Forma"],
      linhas: itens.map((i) => [
        i.codigo_mascarado, i.nome, i.complexidade ?? i.tp_complexidade, i.valor_ambulatorial_centavos / 100, i.valor_hospitalar_centavos / 100, i.instrumentos.join(", "),
        `${mascararForma(i.forma)}${i.forma_nome ? ` ${i.forma_nome}` : ""}`,
      ]),
    }],
  };
}

/** Uma relação oficial inteira (sem o filtro da tela): código e nome em colunas separadas. */
export function planilhaDaRelacao(nome: string, tabela: TabelaDaRelacao): Planilha {
  const colunas: string[] = [];
  for (const c of tabela.colunas) colunas.push(`${c.rotulo} (código)`, `${c.rotulo} (nome)`);
  if (tabela.temRepeticoes) colunas.push("Repetições no arquivo");
  const linhas = tabela.linhas.map((l) => {
    const cel: (string | number)[] = [];
    for (const c of tabela.colunas) { const x = l.celulas[c.id]; cel.push(x?.codigo ?? "", x?.nome ?? ""); }
    if (tabela.temRepeticoes) cel.push(l.repeticoes);
    return cel;
  });
  return { titulo: nome, abas: [{ nome: nomeDeAba(nome), colunas, linhas }] };
}

/** Colunas de uma lista de linhas oficiais: o valor de cada campo, a descrição oficial quando há e os nomes dos códigos. */
function abaDeLinhas(nome: string, linhas: LinhaOficial[]): AbaDePlanilha {
  const campos: string[] = [];
  const comDescricao = new Set<string>();
  const nomes: string[] = [];
  const rotuloDoNome = (n: { tabela: string; colunas: string[] }) => `Nome (${n.tabela}: ${n.colunas.join(", ")})`;
  for (const l of linhas) {
    for (const c of l.campos) { if (!campos.includes(c.coluna)) campos.push(c.coluna); if (c.descricao) comDescricao.add(c.coluna); }
    for (const n of l.nomes) { const r = rotuloDoNome(n); if (!nomes.includes(r)) nomes.push(r); }
  }
  const colunas = [...campos.flatMap((c) => (comDescricao.has(c) ? [c, `${c} (descrição)`] : [c])), ...nomes, "Repetições no arquivo"];
  const celulas = linhas.map((l) => {
    const cel: (string | number | null)[] = [];
    for (const c of campos) {
      const x = l.campos.find((y) => y.coluna === c);
      cel.push(x?.valor ?? null);
      if (comDescricao.has(c)) cel.push(x?.descricao ?? null);
    }
    for (const r of nomes) {
      const n = l.nomes.find((y) => rotuloDoNome(y) === r);
      cel.push(n ? n.encontrados.map((e) => Object.values(e).join(" · ")).join(" | ") : null);
    }
    cel.push(l.quantidade);
    return cel;
  });
  return { nome, colunas, linhas: celulas };
}

/** A ficha inteira: uma aba para o procedimento e uma por relação oficial (completude: nada fica de fora). */
export function planilhaDaFicha(ficha: Ficha): Planilha {
  const usados = new Set<string>();
  const unico = (base: string) => {
    let n = nomeDeAba(base), i = 2;
    while (usados.has(n.toLowerCase())) n = `${nomeDeAba(base).slice(0, 28)} ${i++}`;
    usados.add(n.toLowerCase());
    return n;
  };
  const abas: AbaDePlanilha[] = [{ ...abaDeLinhas(unico("Procedimento"), ficha.procedimento) }];
  for (const r of ficha.relacoes) {
    if (r.linhas.length === 0) continue;
    // Nome em português quando o programa conhece a relação; senão, o nome da tabela sem prefixo.
    const legivel = nomeDaRelacao(r);
    const base = legivel.startsWith(r.tabela) ? r.tabela.replace(/^(rl_procedimento_|rl_|tb_)/, "") : legivel;
    abas.push(abaDeLinhas(unico(base), r.linhas));
  }
  return { titulo: `Ficha ${ficha.codigo_mascarado} (${ficha.rotulo})`, abas };
}
