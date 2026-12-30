import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { ProvedorDeAvisos } from "../../componentes/base/Avisos";
import * as comandos from "../../api/comandos";
import type { EstadoTuss } from "../../api/tipos";
import { AbaTuss } from "./AbaTuss";

vi.mock("../../api/comandos");
const m = vi.mocked(comandos);

const RESUMO = { vigentes: 3, mapeados: 1, sem_equivalente: 0, pendentes: 2, pares: 1 };
const SEM_PLANILHA: EstadoTuss = { planilha_instalada: false, fonte: null, pasta: "D:/dados/tuss", sigtap_carregado: false, resumo: null, erro: null };
const COM_PLANILHA: EstadoTuss = { ...SEM_PLANILHA, planilha_instalada: true, fonte: { origem: "https://ans/x.zip", data: "2026-12-16" }, sigtap_carregado: true, resumo: RESUMO };

const abrir = () => render(<ProvedorDeAvisos><AbaTuss /></ProvedorDeAvisos>);
beforeEach(() => {
  vi.resetAllMocks();
  m.tuss20Estado.mockResolvedValue({ planilha_instalada: true, fonte: { origem: "https://ans/x.zip", data: "2026-12-29" } });
});

test("sem a planilha, oferece baixar e importar", async () => {
  m.tussEstado.mockResolvedValue(SEM_PLANILHA);
  abrir();
  expect(await screen.findByText(/Não instalada/)).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Download" })).toBeInTheDocument();
});

test("baixar da ANS instala e atualiza o estado", async () => {
  m.tussEstado.mockResolvedValueOnce(SEM_PLANILHA).mockResolvedValue(COM_PLANILHA);
  m.tussBaixar.mockResolvedValue({ codigos: 3, vigentes: 3 });
  abrir();
  await userEvent.click(await screen.findByRole("button", { name: "Download" }));
  expect(await screen.findByText(/3 códigos vigentes: 1 com par/)).toBeInTheDocument();
  expect(m.tussBaixar).toHaveBeenCalledWith(undefined);
});

test("portal bloqueado mostra a orientação e deixa importar a planilha", async () => {
  m.tussEstado.mockResolvedValueOnce(SEM_PLANILHA).mockResolvedValue(COM_PLANILHA);
  m.tussBaixar.mockRejectedValue("O portal da ANS recusou o acesso automático (HTTP 403). Alternativa: baixe o ZIP.");
  m.escolherPlanilhaTuss.mockResolvedValue("D:/Downloads/tuss22.xlsx");
  m.tussImportar.mockResolvedValue({ codigos: 3, vigentes: 3 });
  abrir();
  await userEvent.click(await screen.findByRole("button", { name: "Download" }));
  expect(await screen.findByRole("alert")).toHaveTextContent("recusou o acesso automático");
  await userEvent.click(screen.getByRole("button", { name: "Importar planilha…" }));
  await waitFor(() => expect(m.tussImportar).toHaveBeenCalledWith("D:/Downloads/tuss22.xlsx"));
});
