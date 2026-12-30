import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import * as comandos from "../../api/comandos";
import { Colaborar } from "./Colaborar";

vi.mock("../../api/comandos");
const m = vi.mocked(comandos);
beforeEach(() => { vi.resetAllMocks(); });

test("sem o serviço, não aparece nada", async () => {
  m.tussParticiparEstado.mockResolvedValue({ consenso_publicado: false, disponivel: false, ligado: false, pendentes: 0 });
  const { container } = render(<Colaborar />);
  await vi.waitFor(() => expect(m.tussParticiparEstado).toHaveBeenCalled());
  expect(container).toBeEmptyDOMElement();
});

test("desligada por padrão; ligar mostra a fila exata e envia", async () => {
  m.tussParticiparEstado
    .mockResolvedValueOnce({ consenso_publicado: false, disponivel: true, ligado: false, pendentes: 0 })
    .mockResolvedValue({ consenso_publicado: false, disponivel: true, ligado: true, pendentes: 1 });
  m.tussParticiparLigar.mockResolvedValue({ ligado: true });
  m.tussParticiparFila.mockResolvedValue({ chave: "a".repeat(32), votos: [{ tuss: "10101012", sigtap: "0301010072", certo: false }] });
  m.tussParticiparEnviar.mockResolvedValue({ enviados: 1, restantes: 0, aviso: null });
  render(<Colaborar />);
  expect(await screen.findByText(/Desligada\./)).toBeInTheDocument();
  expect(m.tussParticiparEnviar).not.toHaveBeenCalled();
  await userEvent.click(screen.getByRole("button", { name: "Ligar" }));
  await userEvent.click(await screen.findByRole("button", { name: /Ver o que será enviado/ }));
  expect(await screen.findByText(/10101012 × 0301010072: errado/)).toBeInTheDocument();
  await userEvent.click(screen.getByRole("button", { name: "Enviar agora" }));
  expect(await screen.findByText("1 voto(s) enviado(s).")).toBeInTheDocument();
});

test("sem internet mostra o aviso e mantém a fila", async () => {
  m.tussParticiparEstado.mockResolvedValue({ consenso_publicado: false, disponivel: true, ligado: true, pendentes: 2 });
  m.tussParticiparEnviar.mockResolvedValue({ enviados: 0, restantes: 2, aviso: "Sem conexão com o serviço; os votos seguem na fila." });
  render(<Colaborar />);
  await userEvent.click(await screen.findByRole("button", { name: "Enviar agora" }));
  expect(await screen.findByText(/seguem na fila/)).toBeInTheDocument();
});

test("consenso publicado: baixa pelo botão de Download", async () => {
  m.tussParticiparEstado.mockResolvedValue({ consenso_publicado: true, disponivel: false, ligado: false, pendentes: 0 });
  m.tussConsensoBaixar.mockResolvedValue({ codigos: 12 });
  render(<Colaborar />);
  await userEvent.click(await screen.findByRole("button", { name: "Download do consenso" }));
  expect(await screen.findByText(/atualizado: 12 código/)).toBeInTheDocument();
  expect(screen.queryByRole("button", { name: "Ligar" })).toBeNull();
});
