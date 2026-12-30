import { render, screen } from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import type { AptidaoDoProcedimento } from "../../api/tipos";
import * as comandos from "../../api/comandos";
import { FichaUnidade } from "./FichaUnidade";

vi.mock("../../api/comandos");
const m = vi.mocked(comandos);

const base = (o: Partial<AptidaoDoProcedimento> = {}): AptidaoDoProcedimento => ({
  cnes: "1111111", procedimento: "0301010072", apta: true, motivos: [], regra_confirmada: false, avisos: [], ...o,
});

function montar() {
  const cliente = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(<QueryClientProvider client={cliente}><FichaUnidade codigo="0301010072" /></QueryClientProvider>);
}
beforeEach(() => m.aptidaoDoProcedimento.mockReset());

test("unidade apta: diz que está habilitada e marca a regra como não confirmada", async () => {
  m.aptidaoDoProcedimento.mockResolvedValue(base());
  montar();
  expect(await screen.findByText("A sua unidade está habilitada")).toBeInTheDocument();
  expect(screen.getByText(/ainda não confirmada com rejeição real/i)).toBeInTheDocument();
});

test("unidade não apta mas terceiro contratado apto: 'apta por terceiro', com o nome e o aviso de confirmar o contrato", async () => {
  m.aptidaoDoProcedimento.mockResolvedValue(base({
    apta: false, motivos: ["falta a habilitação 0801"],
    terceiros: [{ uf: "MS", cnes: "2222222", nome: "Laboratório Alfa", apta: true, motivos: [] }, { uf: "MS", cnes: "3333333", nome: "Clínica Beta", apta: false, motivos: ["x"] }],
  }));
  montar();
  expect(await screen.findByText("Apta por terceiro contratado")).toBeInTheDocument();
  expect(screen.getByText(/Laboratório Alfa \(confirme o contrato\)/)).toBeInTheDocument();
  expect(screen.queryByText(/Clínica Beta/)).not.toBeInTheDocument();
  expect(screen.getByText("falta a habilitação 0801")).toBeInTheDocument();
});

test("nem a unidade nem os terceiros atendem: diz o que falta e que nenhum terceiro atende", async () => {
  m.aptidaoDoProcedimento.mockResolvedValue(base({ apta: false, motivos: ["falta o serviço 125"], terceiros: [{ uf: "MS", cnes: "3333333", nome: "Clínica Beta", apta: false, motivos: ["x"] }] }));
  montar();
  expect(await screen.findByText("A sua unidade não atende às exigências")).toBeInTheDocument();
  expect(screen.getByText("falta o serviço 125")).toBeInTheDocument();
  expect(screen.getByText(/Nenhum dos terceiros contratados atende/)).toBeInTheDocument();
});

test("sem unidade ou sem o CNES da UF, o bloco não aparece", async () => {
  m.aptidaoDoProcedimento.mockResolvedValue(null);
  const { container } = montar();
  await vi.waitFor(() => expect(m.aptidaoDoProcedimento).toHaveBeenCalled());
  expect(container).toBeEmptyDOMElement();
});

test("habilitação confere e só o serviço falta: 'com ressalva', dizendo qual serviço falta", async () => {
  m.aptidaoDoProcedimento.mockResolvedValue(base({
    apta: false, motivos: ["Serviço/classificação não achado"],
    habilitacao: { exige: true, atende: true },
    servico: { exige: true, atende: false, pares: [{ servico: { codigo: "141", nome: "Serviço X" }, classificacao: { codigo: "002", nome: null }, tem: false }] },
  }));
  montar();
  expect(await screen.findByText("Com ressalva: falta o serviço")).toBeInTheDocument();
  expect(screen.getByText(/141\/002 Serviço X/)).toBeInTheDocument();
  expect(screen.queryByText("Serviço/classificação não achado")).not.toBeInTheDocument(); // sem repetir o serviço
});
