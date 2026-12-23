import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { ProvedorDeAvisos } from "../../componentes/base/Avisos";
import * as comandos from "../../api/comandos";
import type { ResultadoDaComparacao } from "../../api/tipos";
import { CompararRemessas } from "./CompararRemessas";
import { planilhaDaComparacao } from "./modelo";

vi.mock("../../api/comandos");
const m = vi.mocked(comandos);

const rel = (linhas: number) => ({ leiaute: "BPA", competencia: "202608", linhas, achados: [] });
const resultado = (over: Partial<ResultadoDaComparacao> = {}): ResultadoDaComparacao => ({
  tipo: "bpa",
  antes: { ...rel(120), achados: [
    { regra: "SIG-002", severidade: "erro", estado: "nao_confirmada", titulo: "Procedimento não admitido", orientacao: "x", moterro: null, registro: "03", campo: "prd-pa", ocorrencias: 12, exemplos: [5], detalhe: null },
    { regra: "SIG-003", severidade: "advertencia", estado: "nao_confirmada", titulo: "CBO não habilitado", orientacao: "x", moterro: null, registro: "02", campo: "prd-cbo", ocorrencias: 3, exemplos: [2], detalhe: null },
  ] },
  depois: { ...rel(118), achados: [
    { regra: "SIG-003", severidade: "advertencia", estado: "nao_confirmada", titulo: "CBO não habilitado", orientacao: "x", moterro: null, registro: "02", campo: "prd-cbo", ocorrencias: 1, exemplos: [2], detalhe: null },
  ] },
  comparacao: {
    resolvidos: [{ regra: "SIG-002", severidade: "erro", titulo: "Procedimento não admitido", registro: "03", campo: "prd-pa", antes: 12, depois: 0 }],
    novos: [],
    persistem: [{ regra: "SIG-003", severidade: "advertencia", titulo: "CBO não habilitado", registro: "02", campo: "prd-cbo", antes: 3, depois: 1 }],
  },
  valor: { competencia_antes: "202608", competencia_depois: "202608", total_antes: 100000, total_depois: 90050, diferenca: -9950, linhas_ignoradas_antes: 0, linhas_ignoradas_depois: 0, competencias_diferentes: false },
  texto: "COMPARACAO",
  ...over,
});

function abrir() {
  return render(<ProvedorDeAvisos><CompararRemessas /></ProvedorDeAvisos>);
}
beforeEach(() => vi.resetAllMocks());

async function escolherDois() {
  m.escolherArquivoRemessa.mockResolvedValueOnce("D:/h/ANTES.TXT").mockResolvedValueOnce("D:/h/DEPOIS.TXT");
  await userEvent.click(screen.getByRole("button", { name: "Escolher o arquivo antes da correção…" }));
  await screen.findByText(/Antes: ANTES\.TXT/);
  await userEvent.click(screen.getByRole("button", { name: "Escolher o arquivo depois da correção…" }));
  await screen.findByText(/Depois: DEPOIS\.TXT/);
}

test("sem os dois arquivos, Comparar fica desligado e nada é lido", () => {
  abrir();
  expect(screen.getByRole("button", { name: "Comparar" })).toBeDisabled();
  expect(screen.getByText(/Nenhuma comparação feita ainda/)).toBeInTheDocument();
  expect(m.compararRemessas).not.toHaveBeenCalled();
});

test("compara e mostra resolvidas, que continuam, valor e totais antes → depois", async () => {
  m.compararRemessas.mockResolvedValue(resultado());
  abrir();
  await escolherDois();
  await userEvent.click(screen.getByRole("button", { name: "Comparar" }));
  const resumo = await screen.findByRole("region", { name: "Resumo da comparação" });
  expect(m.compararRemessas).toHaveBeenCalledWith("D:/h/ANTES.TXT", "D:/h/DEPOIS.TXT", "auto");
  expect(resumo).toHaveTextContent("12 → 0");
  expect(resumo).toHaveTextContent("3 → 1");
  expect(screen.getByText(/A correção não criou erro novo/)).toBeInTheDocument();
  const valor = screen.getByRole("region", { name: "Diferença de valor SIGTAP entre os arquivos" });
  expect(valor).toHaveTextContent("−");
  expect(valor).toHaveTextContent("99,50");
  expect(within(screen.getByRole("region", { name: "Regras resolvidas" })).getByText("SIG-002")).toBeInTheDocument();
  expect(within(screen.getByRole("region", { name: "Regras que continuam" })).getByText("3 → 1")).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Exportar planilha" })).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Salvar comparação (.txt)" })).toBeInTheDocument();
});

test("erro novo é dito com todas as letras e a impressão chama o navegador", async () => {
  const base = resultado();
  m.compararRemessas.mockResolvedValue(resultado({ comparacao: { ...base.comparacao, novos: [{ regra: "CTL-001", severidade: "erro", titulo: "Controle", registro: "01", campo: "ctl", antes: 0, depois: 1 }] } }));
  abrir();
  await escolherDois();
  await userEvent.click(screen.getByRole("button", { name: "Comparar" }));
  expect(await screen.findByText(/A correção criou erro novo/)).toBeInTheDocument();
  const imprimir = vi.spyOn(window, "print").mockImplementation(() => {});
  await userEvent.click(screen.getByRole("button", { name: "Imprimir comparação" }));
  expect(imprimir).toHaveBeenCalledTimes(1);
});

test("sem valor, explica o que fazer; erro do backend aparece com orientação", async () => {
  m.compararRemessas.mockResolvedValueOnce(resultado({ valor: null }));
  abrir();
  await escolherDois();
  await userEvent.click(screen.getByRole("button", { name: "Comparar" }));
  expect(await screen.findByText(/diferença de valor não foi calculada/)).toBeInTheDocument();
  m.compararRemessas.mockRejectedValueOnce("Os dois arquivos são de tipos diferentes. Escolha dois arquivos do mesmo tipo.");
  await userEvent.click(screen.getByRole("button", { name: "Comparar" }));
  expect(await screen.findByRole("alert")).toHaveTextContent("tipos diferentes");
  await waitFor(() => expect(screen.queryByRole("region", { name: "Resumo da comparação" })).toBeNull());
});

test("a planilha traz estrutura e valores em reais, sem nome de arquivo", () => {
  const pl = planilhaDaComparacao(resultado());
  expect(pl.abas[0]!.linhas).toContainEqual(["Diferença (R$)", -99.5]);
  expect(pl.abas[1]!.linhas).toHaveLength(2);
  expect(JSON.stringify(pl)).not.toMatch(/ANTES|DEPOIS|\.TXT/);
});

test("arquivos de conteúdo igual: avisa e orienta escolher o corrigido", async () => {
  m.compararRemessas.mockResolvedValue(resultado({ conteudo_igual: true }));
  abrir();
  await escolherDois();
  await userEvent.click(screen.getByRole("button", { name: "Comparar" }));
  expect(await screen.findByText(/exatamente o mesmo conteúdo/)).toBeInTheDocument();
  expect(screen.getByText(/Escolha, em "depois da correção", o arquivo já corrigido/)).toBeInTheDocument();
});

test("a planilha tem a aba Regras com novas, resolvidas e que continuam, antes e depois", () => {
  const pl = planilhaDaComparacao(resultado());
  expect(pl.abas[1]!.nome).toBe("Regras");
  expect(pl.abas[1]!.linhas).toEqual([
    ["Resolvida", "Erro", "SIG-002", "Procedimento não admitido", "linha tipo 03 · campo prd-pa", 12, 0],
    ["Continua", "Advertência", "SIG-003", "CBO não habilitado", "linha tipo 02 · campo prd-cbo", 3, 1],
  ]);
});
