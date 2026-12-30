import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { ProvedorDeAvisos } from "../../componentes/base/Avisos";
import * as comandos from "../../api/comandos";
import { Tuss20 } from "./Tuss20";

vi.mock("../../api/comandos");
const m = vi.mocked(comandos);
const abrir = () => render(<ProvedorDeAvisos><Tuss20 /></ProvedorDeAvisos>);
beforeEach(() => { vi.resetAllMocks(); });

test("sem a TUSS 20, oferece o download e depois mostra a origem", async () => {
  m.tuss20Estado.mockResolvedValueOnce({ planilha_instalada: false, fonte: null })
    .mockResolvedValue({ planilha_instalada: true, fonte: { origem: "https://ans/x_202611.zip", data: "2026-12-29" } });
  m.tuss20Baixar.mockResolvedValue({ apresentacoes: 45948 });
  abrir();
  expect(await screen.findByText(/Não instalada/)).toBeInTheDocument();
  await userEvent.click(screen.getByRole("button", { name: "Download da TUSS 20" }));
  expect(await screen.findByText(/Instalada \(https:\/\/ans\/x_202611\.zip, 2026-12-29\)/)).toBeInTheDocument();
  expect(m.tuss20Baixar).toHaveBeenCalledTimes(1);
});

test("erro do download aparece com a orientação", async () => {
  m.tuss20Estado.mockResolvedValue({ planilha_instalada: false, fonte: null });
  m.tuss20Baixar.mockRejectedValue("O portal da ANS recusou o acesso automático (HTTP 403).");
  abrir();
  await userEvent.click(await screen.findByRole("button", { name: "Download da TUSS 20" }));
  expect(await screen.findByRole("alert")).toHaveTextContent(/recusou o acesso/);
});
