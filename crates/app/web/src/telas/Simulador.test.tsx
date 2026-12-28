import { vi } from "vitest";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { ProvedorDeAvisos } from "../componentes/base/Avisos";

vi.mock("../api/comandos", () => ({ simular: vi.fn(), exportar: vi.fn() }));
import * as c from "../api/comandos";
import { Simulador } from "./Simulador";

const SIM = {
  competencia: "202609", nao_encontrados: ["9999999999"], incompativeis: [{ a: "0301010072", b: "0301010080" }],
  total_ambulatorial: 1000, total_hospitalar: 250, por_financiamento: { "04": 1000 }, por_financiamento_hospitalar: { "04": 250 }, aviso: "Conta feita só com a tabela.",
  itens: [{ codigo: "0301010072", nome: "CONSULTA", quantidade: 10, sa_unitario: 100, sh_unitario: 0, sp_unitario: 0, sa: 1000, sh: 0, sp: 0, hospitalar: 0, financiamento: "04", avisos: ["Quantidade 10 acima da máxima (5). Regra não confirmada."] }],
};

function tela() {
  return render(<QueryClientProvider client={new QueryClient()}><ProvedorDeAvisos><Simulador /></ProvedorDeAvisos></QueryClientProvider>);
}

test("recusa texto inválido sem chamar o programa", async () => {
  tela();
  await userEvent.type(screen.getByLabelText("Procedimentos e quantidades"), "0301010072");
  await userEvent.click(screen.getByRole("button", { name: "Simular" }));
  expect(screen.getByRole("alert")).toHaveTextContent("Linha 1");
  expect(c.simular).not.toHaveBeenCalled();
});

test("simula, mostra totais, avisos como não confirmados e o que ficou de fora", async () => {
  vi.mocked(c.simular).mockResolvedValue(SIM);
  tela();
  await userEvent.type(screen.getByLabelText("Procedimentos e quantidades"), "03.01.01.007-2 10");
  await userEvent.click(screen.getByRole("button", { name: "Simular" }));
  await waitFor(() => expect(screen.getByRole("region", { name: "Resultado da simulação" })).toBeInTheDocument());
  expect(c.simular).toHaveBeenCalledWith([{ codigo: "0301010072", quantidade: 10 }], undefined);
  expect(screen.getByText("Regras não confirmadas")).toBeInTheDocument();
  expect(screen.getByText(/Quantidade 10 acima da máxima/)).toBeInTheDocument();
  expect(screen.getByText(/são marcados como incompatíveis/)).toBeInTheDocument();
  expect(screen.getByText(/Fora dos totais.*9999999999/)).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Imprimir" })).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Exportar" })).toBeInTheDocument();
});

test("não soma SA, SH e SP numa linha única e não mostra financiamento zerado", async () => {
  vi.mocked(c.simular).mockResolvedValue({
    ...SIM, total_ambulatorial: 8569, total_hospitalar: 8569, por_financiamento: { "06": 8569 }, por_financiamento_hospitalar: { "06": 8569 },
    itens: [{ ...SIM.itens[0]!, codigo: "0201010160", sa_unitario: 8569, sh_unitario: 6815, sp_unitario: 1754, sa: 8569, sh: 6815, sp: 1754, hospitalar: 8569, financiamento: "06", avisos: [] }],
  });
  tela();
  await userEvent.type(screen.getByLabelText("Procedimentos e quantidades"), "02.01.01.016-0 1");
  await userEvent.click(screen.getByRole("button", { name: "Simular" }));
  const r = await screen.findByRole("region", { name: "Resultado da simulação" });
  expect(r.textContent).not.toMatch(/171,38/);
  expect(r.textContent).not.toMatch(/\bTotal\b/);
  expect(r).toHaveTextContent("Por financiamento: ambulatorial (SA)");
  expect(r).toHaveTextContent("Por financiamento: hospitalar (SH + SP)");
});

test("linha com erro tira o resultado anterior da tela", async () => {
  vi.mocked(c.simular).mockResolvedValue(SIM);
  tela();
  const campo = screen.getByLabelText("Procedimentos e quantidades");
  await userEvent.type(campo, "03.01.01.007-2 10");
  await userEvent.click(screen.getByRole("button", { name: "Simular" }));
  await screen.findByRole("region", { name: "Resultado da simulação" });
  await userEvent.clear(campo);
  await userEvent.type(campo, "0301010072");
  await userEvent.click(screen.getByRole("button", { name: "Simular" }));
  expect(screen.getByRole("alert")).toHaveTextContent("Linha 1");
  expect(screen.queryByRole("region", { name: "Resultado da simulação" })).not.toBeInTheDocument();
});
