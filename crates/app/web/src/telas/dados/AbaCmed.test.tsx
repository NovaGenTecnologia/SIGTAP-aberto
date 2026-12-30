import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import * as comandos from "../../api/comandos";
import { AbaCmed } from "./AbaCmed";

vi.mock("../../api/comandos");
const m = vi.mocked(comandos);
beforeEach(() => { vi.resetAllMocks(); });

test("sem a lista, oferece o download e avisa que é preço máximo", async () => {
  m.cmedEstado.mockResolvedValue({ instalada: false });
  render(<AbaCmed />);
  expect(await screen.findByText("Não instalada.")).toBeInTheDocument();
  expect(screen.getByText(/não o valor pago pelo SUS/)).toBeInTheDocument();
});

test("baixar mostra a quantidade e a data da lista", async () => {
  m.cmedEstado.mockResolvedValue({ instalada: false });
  m.cmedBaixar.mockResolvedValue({ instalada: true, apresentacoes: 26635, modificado_em: "Tue, 29 Dec 2026 13:37:43 GMT", obtido_em: "2026-12-29T19:00:00Z" });
  render(<AbaCmed />);
  await userEvent.click(await screen.findByRole("button", { name: "Download" }));
  expect(await screen.findByText(/26\.635 apresentações, lista de 29\/12\/2026/)).toBeInTheDocument();
});

test("falha no download mostra o motivo", async () => {
  m.cmedEstado.mockResolvedValue({ instalada: false });
  m.cmedBaixar.mockRejectedValue("Não consegui baixar a lista da CMED (rede). Tente de novo mais tarde.");
  render(<AbaCmed />);
  await userEvent.click(await screen.findByRole("button", { name: "Download" }));
  expect(await screen.findByRole("alert")).toHaveTextContent("Tente de novo mais tarde");
});
