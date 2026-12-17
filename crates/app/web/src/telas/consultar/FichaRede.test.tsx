import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import type { RedeDoProcedimento } from "../../api/tipos";
import * as comandos from "../../api/comandos";
import { FichaRede } from "./FichaRede";

vi.mock("../../api/comandos");
const m = vi.mocked(comandos);

const exemplo = (o: Partial<RedeDoProcedimento> = {}): RedeDoProcedimento => ({
  procedimento: "0301010072", exige: null, exige_servico: null, competencia_cnes: "202609", competencia_sigtap: "202609",
  regra_confirmada: false, escopo: "municipio",
  municipio: { nome: "Campo Grande", codigo: "500270", aptos: 2, estabelecimentos: 40 },
  regiao: { nome: "Campo Grande", aptos: 3, estabelecimentos: 60 },
  uf: { nome: "MS", aptos: 9, estabelecimentos: 300 },
  lista: [
    { cnes: "1111111", nome: "Hospital A", municipio: "500270", municipio_nome: "Campo Grande", tipo: "05", tipo_nome: "Hospital Geral", minha: true },
    { cnes: "2222222", nome: "Hospital B", municipio: "500270", municipio_nome: "Campo Grande", tipo: "05", tipo_nome: "Hospital Geral", minha: false },
  ],
  lista_total: 2, aviso_escopo: null, ...o,
});

function montar() {
  const cliente = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(<QueryClientProvider client={cliente}><FichaRede codigo="0301010072" /></QueryClientProvider>);
}

beforeEach(() => m.rede.mockReset());

test("mostra as contagens, a lista e o aviso de que a regra não está confirmada", async () => {
  m.rede.mockResolvedValue(exemplo());
  montar();
  expect(await screen.findByText("Hospital B")).toBeInTheDocument();
  expect(screen.getByText(/a sua unidade/)).toBeInTheDocument();
  expect(screen.getByText(/Regra de aptidão ainda não confirmada/)).toBeInTheDocument();
  expect(screen.queryByText(/CNES guardado/)).not.toBeInTheDocument();
});

test("o aviso de escopo parcial do CNES fica visível", async () => {
  m.rede.mockResolvedValue(exemplo({ aviso_escopo: "O CNES guardado é só o município 500270." }));
  montar();
  expect(await screen.findByText("O CNES guardado é só o município 500270.")).toBeVisible();
});

test("trocar o recorte pede a lista da região", async () => {
  const u = userEvent.setup();
  m.rede.mockResolvedValue(exemplo());
  montar();
  await screen.findByText("Hospital B");
  await u.click(screen.getByRole("radio", { name: "Região de saúde" }));
  await waitFor(() => expect(m.rede).toHaveBeenLastCalledWith("0301010072", "regiao", undefined));
});

test("sem região de saúde a opção some", async () => {
  m.rede.mockResolvedValue(exemplo({ regiao: null }));
  montar();
  await screen.findByText("Hospital B");
  expect(screen.queryByRole("radio", { name: "Região de saúde" })).not.toBeInTheDocument();
});

test("sem unidade escolhida convida a escolher, sem erro genérico", async () => {
  m.rede.mockRejectedValueOnce(new Error("nenhuma unidade escolhida. Escolha a sua unidade em Minha unidade"));
  montar();
  expect(await screen.findByText("Escolha a sua unidade")).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Escolher a unidade" })).toBeInTheDocument();
});

test("lista vazia explica o que significa apto", async () => {
  m.rede.mockResolvedValue(exemplo({ lista: [], lista_total: 0 }));
  montar();
  expect(await screen.findByText("Nenhum estabelecimento apto neste recorte")).toBeInTheDocument();
});

test("sem exigência de habilitação nem serviço, explica em vez de dizer que ninguém está apto", async () => {
  m.rede.mockResolvedValue(exemplo({ exige: false, exige_servico: false, lista: [], lista_total: 0 }));
  montar();
  expect(await screen.findByText(/não exige habilitação nem serviço/)).toBeInTheDocument();
  expect(screen.queryByText(/Nenhum estabelecimento apto/)).not.toBeInTheDocument();
});
