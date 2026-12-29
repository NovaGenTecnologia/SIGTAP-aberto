import { act, render, screen } from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { ProvedorDeAvisos } from "../componentes/base/Avisos";
import { TarefasProvider } from "../dados/TarefasProvider";
import * as comandos from "../api/comandos";
import * as eventos from "../api/eventos";
import { EscolherUnidade } from "./EscolherUnidade";

vi.mock("../api/comandos");
vi.mock("../api/eventos");
const ev = vi.mocked(eventos);
let aoProgresso: (p: any) => void;

function abrir() {
  const cliente = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={cliente}>
      <ProvedorDeAvisos><TarefasProvider><EscolherUnidade aberto aoFechar={() => {}} /></TarefasProvider></ProvedorDeAvisos>
    </QueryClientProvider>,
  );
}

beforeEach(() => {
  vi.resetAllMocks();
  ev.ouvirProgresso.mockImplementation(async (cb) => { aoProgresso = cb; return () => {}; });
  ev.ouvirFimTarefa.mockResolvedValue(() => {});
  ev.ouvirPedidoDeFechar.mockResolvedValue(() => {});
});

test("com o CNES ainda baixando, a busca avisa que só acha unidades quando ele terminar", async () => {
  abrir();
  await screen.findByText(/Busque pelo nome/);
  expect(screen.queryByText(/O CNES ainda está baixando/)).toBeNull();
  act(() => aoProgresso({ fonte: "cnes", tarefa: 1, rotulo: "CNES", fase: "baixando", resumo: "Baixando", mensagem: "x", fracao: 0.2, indeterminado: false }));
  expect(await screen.findByText(/O CNES ainda está baixando/)).toBeInTheDocument();
});
