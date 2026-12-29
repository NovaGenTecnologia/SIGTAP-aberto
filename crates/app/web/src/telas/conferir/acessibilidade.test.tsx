// Acessibilidade da tela "Conferir arquivo" (P5): axe-core sobre cada aba e sobre os estados com
// resultado. Cor e contraste ficam de fora (jsdom não calcula estilos): o e2e com axe no navegador cobre.
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import axe from "axe-core";
import * as comandos from "../../api/comandos";
import type { EstadoDosXsd, ResultadoDaConferencia, ResultadoDaConferenciaTiss } from "../../api/tipos";
import { ProvedorDeAvisos } from "../../componentes/base/Avisos";
import { Conferir } from "../Conferir";

vi.mock("../../api/comandos");
const m = vi.mocked(comandos);

const ETIQUETAS = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];

async function violacoes(raiz: HTMLElement): Promise<string[]> {
  const r = await axe.run(raiz, { runOnly: { type: "tag", values: ETIQUETAS }, rules: { "color-contrast": { enabled: false } } });
  return r.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(" | ")}`);
}

const SEM_XSD: EstadoDosXsd = { instalado: false, versao: null, principal: null, pasta: "D:/dados/tiss_xsd" };

const remessa = (): ResultadoDaConferencia => ({
  arquivo: "x.txt", tipo: "bpa", tamanho_bytes: 1000, cruzou_sigtap: false, cruzou_cnes: false, texto: "RELATORIO",
  relatorio: { leiaute: "BPA", competencia: "202608", linhas: 120, achados: [
    { regra: "SIG-002", severidade: "erro", estado: "nao_confirmada", titulo: "Procedimento não admitido neste instrumento", orientacao: "Registre-o pelo instrumento correto.",
      moterro: null, registro: "03", campo: "prd-pa (27-36)", ocorrencias: 12, exemplos: [5, 9], detalhe: null },
    { regra: "SIG-003", severidade: "advertencia", estado: "nao_confirmada", titulo: "CBO não habilitado", orientacao: "Confira o profissional.",
      moterro: null, registro: "02", campo: "prd-cbo (16-21)", ocorrencias: 3, exemplos: [2], detalhe: null },
  ] },
});

const tiss = (): ResultadoDaConferenciaTiss => ({
  arquivo: "lote.xml", tamanho_bytes: 500, usou_xsd: true, aviso_xsd: null, texto: "RELATORIO-TISS",
  relatorio: { leiaute: "TISS (XML)", competencia: null, linhas: 40, achados: [
    { regra: "TIS-003", severidade: "erro", estado: "nao_confirmada", titulo: "Hash do epílogo não confere", orientacao: "Gere o lote de novo.",
      moterro: null, registro: null, campo: "ans:epilogo/ans:hash", ocorrencias: 1, exemplos: [], detalhe: null },
  ] },
});

function tela() {
  const cliente = new QueryClient({ defaultOptions: { queries: { retry: false }, mutations: { retry: false } } });
  return render(<QueryClientProvider client={cliente}><ProvedorDeAvisos><Conferir /></ProvedorDeAvisos></QueryClientProvider>);
}

beforeEach(() => { vi.resetAllMocks(); m.tissXsdEstado.mockResolvedValue(SEM_XSD); });

test("o verificador pega um problema de verdade (controle de que o teste não passa em vazio)", async () => {
  const { container } = render(<div><button type="button" /><img src="x.png" /></div>);
  const achadas = await violacoes(container);
  expect(achadas.join(" ")).toMatch(/button-name/);
  expect(achadas.join(" ")).toMatch(/image-alt/);
});

test("a tela abre sem violações e as abas se alcançam pelo teclado", async () => {
  const u = userEvent.setup();
  const { container } = tela();
  expect(await violacoes(container)).toEqual([]);
  const abas = screen.getAllByRole("tab");
  expect(abas.map((a) => a.textContent)).toEqual(["Ver arquivo DBF/DBC", "Conferir BPA e APAC", "Comparar remessas", "Conferir XML TISS", "Revisar TUSS × SIGTAP"]);
  abas[0]!.focus();
  await u.keyboard("{ArrowRight}");
  expect(screen.getByRole("tab", { name: "Conferir BPA e APAC" })).toHaveFocus();
  expect(screen.getByRole("tab", { name: "Conferir BPA e APAC" })).toHaveAttribute("aria-selected", "true");
});

test("Conferir BPA e APAC: vazio, com relatório e com erro, sem violações", async () => {
  const u = userEvent.setup();
  const { container } = tela();
  await u.click(screen.getByRole("tab", { name: "Conferir BPA e APAC" }));
  expect(await violacoes(container)).toEqual([]);

  m.escolherArquivoRemessa.mockResolvedValue("D:/hospital/BPA.TXT");
  m.conferirArquivo.mockResolvedValueOnce(remessa());
  await u.click(screen.getByRole("button", { name: "Escolher arquivo…" }));
  await screen.findByText("SIG-002");
  expect(await violacoes(container)).toEqual([]);
  // A região rolável da tabela tem nome e entra na ordem do teclado.
  expect(screen.getByRole("region", { name: "Achados da conferência" })).toHaveAttribute("tabindex", "0");

  m.conferirArquivo.mockRejectedValueOnce("O arquivo não é BPA nem APAC. Confira o tipo.");
  await u.click(screen.getByRole("button", { name: "Conferir outro arquivo" }));
  expect(await screen.findByRole("alert")).toHaveTextContent(/não é BPA nem APAC/);
  expect(await violacoes(container)).toEqual([]);
});

test("Conferir XML TISS: sem XSD e com relatório, sem violações", async () => {
  const u = userEvent.setup();
  const { container } = tela();
  await u.click(screen.getByRole("tab", { name: "Conferir XML TISS" }));
  await screen.findByText(/Baixe em Dados > TISS/);
  expect(await violacoes(container)).toEqual([]);

  m.escolherArquivoTiss.mockResolvedValue("D:/lote.xml");
  m.conferirTiss.mockResolvedValue(tiss());
  await u.click(screen.getByRole("button", { name: /Escolher/ }));
  await screen.findByText("TIS-003");
  expect(await violacoes(container)).toEqual([]);
});

test("Revisar TUSS × SIGTAP abre sem violações", async () => {
  const u = userEvent.setup();
  const { container } = tela();
  await u.click(screen.getByRole("tab", { name: "Revisar TUSS × SIGTAP" }));
  expect(await violacoes(container)).toEqual([]);
});

test("Comparar remessas: vazio e com resultado, sem violações", async () => {
  const u = userEvent.setup();
  const { container } = tela();
  await u.click(screen.getByRole("tab", { name: "Comparar remessas" }));
  expect(await violacoes(container)).toEqual([]);
  m.escolherArquivoRemessa.mockResolvedValueOnce("D:/h/A.TXT").mockResolvedValueOnce("D:/h/B.TXT");
  m.compararRemessas.mockResolvedValue({
    tipo: "bpa", texto: "C", antes: { leiaute: "BPA", competencia: "202608", linhas: 5, achados: [] }, depois: { leiaute: "BPA", competencia: "202608", linhas: 5, achados: [] },
    comparacao: { resolvidos: [{ regra: "SIG-002", severidade: "erro", titulo: "T", registro: "03", campo: "prd-pa", antes: 2, depois: 0 }], novos: [], persistem: [] },
    valor: { competencia_antes: "202608", competencia_depois: "202608", total_antes: 100, total_depois: 50, diferenca: -50, linhas_ignoradas_antes: 0, linhas_ignoradas_depois: 0, competencias_diferentes: false },
  });
  await u.click(screen.getByRole("button", { name: "Escolher o arquivo antes da correção…" }));
  await screen.findByText(/Antes: A\.TXT/);
  await u.click(screen.getByRole("button", { name: "Escolher o arquivo depois da correção…" }));
  await screen.findByText(/Depois: B\.TXT/);
  await u.click(screen.getByRole("button", { name: "Comparar" }));
  await screen.findByRole("region", { name: "Resumo da comparação" });
  expect(await violacoes(container)).toEqual([]);
});
