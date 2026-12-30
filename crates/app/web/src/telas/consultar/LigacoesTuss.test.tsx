import { fireEvent, render, screen } from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import * as comandos from "../../api/comandos";
import { ConsultarTuss, TussRecolhido } from "./ConsultarTuss";
import { FichaTuss } from "./FichaTuss";
import { rotuloDoPar, tipoDoPar } from "./modelo/tuss";

vi.mock("../../api/comandos");
const m = vi.mocked(comandos);

const com = (ui: React.ReactElement) => render(<QueryClientProvider client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}>{ui}</QueryClientProvider>);

beforeEach(() => { m.tussDoSigtap.mockReset(); m.tussConsultar.mockReset(); m.tuss20Consultar.mockReset(); m.tuss20Consultar.mockResolvedValue({ planilha_instalada: false }); });

test("a origem distingue ANS, revisado e semelhança", () => {
  expect(tipoDoPar("ans-2017")).toBe("ans");
  expect(tipoDoPar("revisao-manual")).toBe("revisado");
  expect(tipoDoPar("similaridade-v1")).toBe("similaridade");
  expect(tipoDoPar("xyz")).toBe("outro");
  expect(rotuloDoPar("similaridade-v1")).toMatch(/não confirmado/);
});

test("a ficha lista os códigos TUSS com origem, grau e data", async () => {
  m.tussDoSigtap.mockResolvedValue({ planilha_instalada: false, pares: [
    { tuss: "10101012", termo: null, grau: 3, origem: "ans-2017", data: "2017-04-01", fora_da_versao: true },
    { tuss: "10101039", termo: "Consulta em pronto socorro", grau: null, origem: "similaridade-v1", data: "2026-12-23", fora_da_versao: false },
  ] });
  com(<FichaTuss codigo="0301010072" />);
  expect(await screen.findByText("10101012")).toBeInTheDocument();
  expect(screen.getByText(/TUSS menos específica · ANS 2017 · 2017-04-01/)).toBeInTheDocument();
  expect(screen.getByText(/tipo não definido · por semelhança de nome \(não confirmado\) · 2026-12-23/)).toBeInTheDocument();
  expect(screen.getByText(/termo indisponível/)).toBeInTheDocument();
  expect(screen.getAllByText(/fora da versão da TUSS carregada/)).toHaveLength(1);
});

test("sem par a ficha diz que não há ligação, sem presumir equivalente", async () => {
  m.tussDoSigtap.mockResolvedValue({ planilha_instalada: true, pares: [] });
  com(<FichaTuss codigo="0301010072" />);
  expect(await screen.findByText(/Nenhum código TUSS ligado/)).toBeInTheDocument();
});

test("o item TUSS mostra os procedimentos SIGTAP ligados e orienta quando a TUSS não foi baixada", async () => {
  m.tussConsultar.mockResolvedValue({ planilha_instalada: false, sigtap_carregado: true, total: 2, linhas: [
    { codigo: "10101012", termo: "", situacao: "mapeado", marca: null,
      pares: [{ sigtap: "0301010072", nome: "CONSULTA MEDICA", grau: 3, origem: "ans-2017", data: "2017-04-01" }] },
    { codigo: "10101039", termo: "", situacao: "pendente", marca: null, pares: [] },
  ] });
  com(<ConsultarTuss busca="1010" />);
  expect(await screen.findByText("03.01.01.007-2")).toBeInTheDocument();
  expect(screen.getByText(/Tabela TUSS não baixada/)).toBeInTheDocument();
  expect(screen.getByText(/Sem par no mapa/)).toBeInTheDocument();
});

test("sem termo, o texto muda conforme a TUSS esteja baixada ou não", async () => {
  const par = { tuss: "10101012", termo: null, grau: 3, origem: "ans-2017", data: "2017-04-01", fora_da_versao: true };
  m.tussDoSigtap.mockResolvedValue({ planilha_instalada: true, pares: [par] });
  const a = com(<FichaTuss codigo="0301010072" />);
  expect(await screen.findByText(/o código não está na versão da TUSS carregada/)).toBeInTheDocument();
  expect(screen.queryByText(/baixe a TUSS/)).not.toBeInTheDocument();
  a.unmount();
  m.tussDoSigtap.mockResolvedValue({ planilha_instalada: false, pares: [{ ...par, fora_da_versao: false }] });
  com(<FichaTuss codigo="0301010072" />);
  expect(await screen.findByText(/baixe a TUSS em Dados/)).toBeInTheDocument();
});

import { ordenarPorProximidade, textoDoGrau } from "./modelo/tuss";

test("pares confirmados primeiro, cada grupo por proximidade; parecido sem grau vira relacionado de outro tipo", () => {
  const o = ordenarPorProximidade([
    { grau: null, origem: "similaridade-v1" }, { grau: 4, origem: "ans-2017" }, { grau: null, origem: "similaridade-parecido-v1" },
    { grau: 1, origem: "similaridade-v2" }, { grau: 1, origem: "ans-2017" },
  ]);
  expect(o.map((p) => `${p.grau}/${p.origem}`)).toEqual(["1/ans-2017", "4/ans-2017", "1/similaridade-v2", "null/similaridade-parecido-v1", "null/similaridade-v1"]);
  expect(textoDoGrau(null, "similaridade-parecido-v1")).toBe("relacionado, de outro tipo");
  expect(textoDoGrau(2)).toBe("equivalente, com sinonímia");
});

test("o medicamento da TUSS 20 mostra os itens do SIGTAP ligados a ele", async () => {
  m.tussConsultar.mockResolvedValue({ planilha_instalada: true, sigtap_carregado: true, total: 0, linhas: [] });
  m.tuss20Consultar.mockResolvedValue({ planilha_instalada: true, sigtap_carregado: true, total: 2, linhas: [
    { codigo: "90000001", termo: "LAMOTRIGINA 50 MG", apresentacao: "CX 30 COMP", laboratorio: "LAB", sigtap: [{ sigtap: "0604500041", nome: "LAMOTRIGINA 50 MG (POR COMPRIMIDO)" }] },
    { codigo: "90000002", termo: "LAMOTRIGINA 5 MG", apresentacao: "CX 30 COMP", laboratorio: "LAB", sigtap: [] },
  ] });
  com(<ConsultarTuss busca="lamotrigina" />);
  expect(await screen.findByText("06.04.50.004-1")).toBeInTheDocument();
  expect(screen.getByText(/Nenhum item do SIGTAP ligado/)).toBeInTheDocument();
  expect(screen.getByText(/não confirmadas/)).toBeInTheDocument();
  expect(screen.queryByText(/Nada encontrado/)).toBeNull();
});

test("a barra TUSS da busca mostra a contagem e abre os itens ao clicar; sem achado, não aparece", async () => {
  m.tussConsultar.mockResolvedValue({ planilha_instalada: true, sigtap_carregado: true, total: 1, linhas: [
    { codigo: "10101012", termo: "Consulta", situacao: "pendente", marca: null, pares: [] },
  ] });
  const { unmount } = com(<TussRecolhido busca="10101012" />);
  const barra = await screen.findByRole("button", { name: /TUSS · 1 item/ });
  expect(screen.queryByText("Sem par no mapa (pendente de revisão).")).toBeNull();
  fireEvent.click(barra);
  expect(await screen.findByText(/Sem par no mapa/)).toBeInTheDocument();
  unmount();
  m.tussConsultar.mockResolvedValue({ planilha_instalada: true, sigtap_carregado: true, total: 0, linhas: [] });
  com(<TussRecolhido busca="zzzz" />);
  await screen.findByRole("generic", {}, { timeout: 50 }).catch(() => null);
  expect(screen.queryByRole("button", { name: /TUSS/ })).toBeNull();
});

test("par cujo procedimento não existe na competência vai para o fim, marcado e sem botão de ficha", async () => {
  m.tussConsultar.mockResolvedValue({ planilha_instalada: true, sigtap_carregado: true, total: 1, linhas: [
    { codigo: "10101012", termo: "Consulta", situacao: "mapeado", marca: null, pares: [
      { sigtap: "0301010013", nome: null, grau: 1, origem: "ans-2017", data: "2017-04-01" },
      { sigtap: "0301010072", nome: "CONSULTA MEDICA", grau: 3, origem: "ans-2017", data: "2017-04-01" },
    ] },
  ] });
  com(<ConsultarTuss busca="10101012" />);
  await screen.findByText("CONSULTA MEDICA");
  const itens = screen.getAllByRole("listitem").filter((li) => li.className === "tuss-par");
  expect(itens[0]).toHaveTextContent("03.01.01.007-2");
  expect(itens[1]).toHaveTextContent(/não existe nesta competência/);
  expect(screen.getAllByRole("button", { name: /Abrir a ficha/ })).toHaveLength(1);
});
