import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { ProvedorDeAvisos } from "../../componentes/base/Avisos";
import * as comandos from "../../api/comandos";
import type { EstadoDosXsd } from "../../api/tipos";
import { AbaTiss } from "./AbaTiss";

vi.mock("../../api/comandos");
const m = vi.mocked(comandos);

const SEM_XSD: EstadoDosXsd = { instalado: false, versao: null, principal: null, pasta: "D:/dados/tiss_xsd" };
const COM_XSD: EstadoDosXsd = { instalado: true, versao: "4.03.00", principal: "D:/dados/tiss_xsd/v040300/tissV4_03_00.xsd", pasta: "D:/dados/tiss_xsd", arquivos: 9 };

const abrir = () => render(<ProvedorDeAvisos><AbaTiss /></ProvedorDeAvisos>);
beforeEach(() => { vi.resetAllMocks(); m.tissXsdEstado.mockResolvedValue(SEM_XSD); });

test("sem XSD, explica a alternativa manual", async () => {
  abrir();
  expect(await screen.findByText(/Não instalados/)).toBeInTheDocument();
  expect(screen.getByText(/portal da ANS recusar o download automático/)).toBeInTheDocument();
});

test("baixar da ANS instala e mostra a versão", async () => {
  m.tissXsdBaixar.mockResolvedValue(COM_XSD);
  abrir();
  await userEvent.click(await screen.findByRole("button", { name: "Baixar da ANS" }));
  expect(await screen.findByText(/padrão 4.03.00/)).toBeInTheDocument();
  expect(m.tissXsdBaixar).toHaveBeenCalledWith();
});

test("portal bloqueado mostra o erro com a orientação e deixa importar o ZIP", async () => {
  m.tissXsdBaixar.mockRejectedValue("O portal da ANS recusou o acesso automático (HTTP 403). Alternativa: baixe o ZIP.");
  m.escolherZipXsd.mockResolvedValue("D:/Downloads/comunicacao.zip");
  m.tissXsdImportar.mockResolvedValue(COM_XSD);
  abrir();
  await userEvent.click(await screen.findByRole("button", { name: "Baixar da ANS" }));
  expect(await screen.findByRole("alert")).toHaveTextContent("recusou o acesso automático");
  await userEvent.click(screen.getByRole("button", { name: "Importar ZIP…" }));
  expect(await screen.findByText(/padrão 4.03.00/)).toBeInTheDocument();
  expect(m.tissXsdImportar).toHaveBeenCalledWith("D:/Downloads/comunicacao.zip");
  expect(screen.queryByRole("alert")).toBeNull();
});

test("desistir da janela do ZIP não importa nem mostra erro", async () => {
  m.escolherZipXsd.mockResolvedValue(null);
  abrir();
  await userEvent.click(await screen.findByRole("button", { name: "Importar ZIP…" }));
  await waitFor(() => expect(m.escolherZipXsd).toHaveBeenCalled());
  expect(m.tissXsdImportar).not.toHaveBeenCalled();
  expect(screen.queryByRole("alert")).toBeNull();
});

test("importar pasta usa o caminho escolhido", async () => {
  m.escolherPastaXsd.mockResolvedValue("D:/xsd");
  m.tissXsdImportar.mockResolvedValue(COM_XSD);
  abrir();
  await userEvent.click(await screen.findByRole("button", { name: "Importar pasta…" }));
  await waitFor(() => expect(m.tissXsdImportar).toHaveBeenCalledWith("D:/xsd"));
});

