import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import * as comandos from "../../api/comandos";
import type { MedicamentosDoSigtap } from "../../api/tipos";
import { MedicamentosTuss } from "./MedicamentosTuss";

vi.mock("../../api/comandos");
const m = vi.mocked(comandos);
const abrir = (r: MedicamentosDoSigtap) => {
  m.tuss20DoSigtap.mockResolvedValue(r);
  render(<QueryClientProvider client={new QueryClient()}><MedicamentosTuss codigo="0604500114" /></QueryClientProvider>);
};
beforeEach(() => { vi.resetAllMocks(); });

test("sem a TUSS 20, manda baixar em Dados", async () => {
  abrir({ planilha_instalada: false });
  expect(await screen.findByText(/Baixe a TUSS 20 em Dados/)).toBeInTheDocument();
});

test("lista as apresentações como não confirmadas, com o total", async () => {
  abrir({
    planilha_instalada: true, situacao: "ligado", total: 45,
    linhas: [{ codigo: "90000001", termo: "LEVETIRACETAM", apresentacao: "750 MG COM REV CT BL X 60", laboratorio: "SUN" }],
  });
  expect(await screen.findByText(/NÃO CONFIRMADO: 45 apresentações/)).toBeInTheDocument();
  expect(screen.getByText(/Mostrando 1/)).toBeInTheDocument();
  expect(screen.getByText("750 MG COM REV CT BL X 60")).toBeInTheDocument();
});

test("com a CMED, mostra o preço máximo e avisa que não é o valor do SUS", async () => {
  abrir({
    planilha_instalada: true, situacao: "ligado", total: 1, preco_da_cmed: true,
    linhas: [{ codigo: "90000001", termo: "ORENCIA", apresentacao: "250 MG", laboratorio: "BMS", pf: { centavos: 209820, marcado: false }, pmvg: { centavos: 168297, marcado: true } }],
  });
  expect(await screen.findByText(/Fábrica .*2\.098,20 · Governo .*1\.682,97\*/)).toBeInTheDocument();
  expect(screen.getByText(/não é o valor pago pelo SUS/)).toBeInTheDocument();
});

test("associação e sem correspondência explicam por que não ligou", async () => {
  abrir({ planilha_instalada: true, situacao: "associacao", total: 0, linhas: [] });
  expect(await screen.findByText(/Associação de substâncias/)).toBeInTheDocument();
});
