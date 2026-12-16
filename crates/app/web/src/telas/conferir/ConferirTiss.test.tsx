import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { ProvedorDeAvisos } from "../../componentes/base/Avisos";
import * as comandos from "../../api/comandos";
import type { EstadoDosXsd, ResultadoDaConferenciaTiss } from "../../api/tipos";
import { ConferirTiss } from "./ConferirTiss";

vi.mock("../../api/comandos");
const m = vi.mocked(comandos);

const SEM_XSD: EstadoDosXsd = { instalado: false, versao: null, principal: null, pasta: "D:/dados/tiss_xsd" };
const COM_XSD: EstadoDosXsd = { instalado: true, versao: "4.03.00", principal: "D:/dados/tiss_xsd/v040300/tissV4_03_00.xsd", pasta: "D:/dados/tiss_xsd", arquivos: 9 };

const resultado = (over: Partial<ResultadoDaConferenciaTiss> = {}): ResultadoDaConferenciaTiss => ({
  arquivo: "lote.xml", tamanho_bytes: 500, usou_xsd: true, aviso_xsd: null, texto: "RELATORIO-TISS",
  relatorio: { leiaute: "TISS (XML), padrão 4.03.00", competencia: null, linhas: 40, achados: [
    { regra: "TIS-003", severidade: "erro", estado: "nao_confirmada", titulo: "Hash do epílogo não confere", orientacao: "Gere o lote de novo no sistema de origem.",
      moterro: null, registro: null, campo: "ans:epilogo/ans:hash", ocorrencias: 1, exemplos: [], detalhe: null },
  ] },
  ...over,
});

function abrir() {
  return render(<ProvedorDeAvisos><ConferirTiss /></ProvedorDeAvisos>);
}
beforeEach(() => { vi.resetAllMocks(); m.tissXsdEstado.mockResolvedValue(SEM_XSD); });

test("sem XSD, explica a alternativa manual e não confere nada", async () => {
  abrir();
  expect(await screen.findByText(/Não instalados/)).toBeInTheDocument();
  expect(screen.getByText(/portal da ANS \(gov.br\) pode recusar/)).toBeInTheDocument();
  expect(screen.getByText(/Nenhum XML conferido ainda/)).toBeInTheDocument();
  expect(m.conferirTiss).not.toHaveBeenCalled();
});

test("baixar da ANS instala e mostra a versão", async () => {
  m.tissXsdBaixar.mockResolvedValue(COM_XSD);
  abrir();
  await userEvent.click(await screen.findByRole("button", { name: "Baixar da ANS" }));
  expect(await screen.findByText(/padrão de comunicação 4.03.00/)).toBeInTheDocument();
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
  expect(await screen.findByText(/padrão de comunicação 4.03.00/)).toBeInTheDocument();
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

test("mostra o relatório do XML com regra não confirmada e salva o texto do motor", async () => {
  m.escolherArquivoTiss.mockResolvedValue("D:/hospital/PACIENTE_JOAO.xml");
  m.conferirTiss.mockResolvedValue(resultado());
  m.salvarRelatorio.mockResolvedValue("D:/rel.txt");
  abrir();
  await userEvent.click(await screen.findByRole("button", { name: "Escolher XML…" }));
  await screen.findByText("TIS-003");
  expect(m.conferirTiss).toHaveBeenCalledWith("D:/hospital/PACIENTE_JOAO.xml");
  expect(screen.getByText("regra não confirmada")).toBeInTheDocument();
  expect(screen.getByText("Gere o lote de novo no sistema de origem.")).toBeInTheDocument();
  expect(screen.getByText(/1 erro\(s\) para corrigir/)).toBeInTheDocument();
  await userEvent.click(screen.getByRole("button", { name: "Salvar relatório (.txt)" }));
  expect(m.salvarRelatorio).toHaveBeenCalledWith("conferencia-tiss", "RELATORIO-TISS");
});

test("avisa quando os XSD instalados não puderam ser usados", async () => {
  m.escolherArquivoTiss.mockResolvedValue("D:/x.xml");
  m.conferirTiss.mockResolvedValue(resultado({ usou_xsd: false, aviso_xsd: "Os XSD instalados não puderam ser usados. Importe-os de novo." }));
  abrir();
  await userEvent.click(await screen.findByRole("button", { name: "Escolher XML…" }));
  await screen.findByText(/não puderam ser usados/);
});

test("erro do programa aparece com a orientação", async () => {
  m.escolherArquivoTiss.mockResolvedValue("D:/x.xml");
  m.conferirTiss.mockRejectedValue(new Error("Não consegui abrir o arquivo. Escolha o arquivo de novo."));
  abrir();
  await userEvent.click(await screen.findByRole("button", { name: "Escolher XML…" }));
  expect(await screen.findByRole("alert")).toHaveTextContent("Escolha o arquivo de novo");
});
