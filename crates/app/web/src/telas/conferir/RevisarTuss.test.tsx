import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { ProvedorDeAvisos } from "../../componentes/base/Avisos";
import * as comandos from "../../api/comandos";
import type { EstadoTuss, FilaTuss, LinhaTuss } from "../../api/tipos";
import { RevisarTuss } from "./RevisarTuss";

vi.mock("../../api/comandos");
const m = vi.mocked(comandos);

const RESUMO = { vigentes: 3, mapeados: 1, sem_equivalente: 0, pendentes: 2, pares: 1 };
const SEM_PLANILHA: EstadoTuss = { planilha_instalada: false, fonte: null, pasta: "D:/dados/tuss", sigtap_carregado: false, resumo: null, erro: null };
const COM_PLANILHA: EstadoTuss = { ...SEM_PLANILHA, planilha_instalada: true, fonte: { origem: "https://ans/x.zip", data: "2026-12-16" }, sigtap_carregado: true, resumo: RESUMO };

const linha = (over: Partial<LinhaTuss> = {}): LinhaTuss => ({ codigo: "20101015", termo: "Radiografia de tórax", situacao: "pendente", pares: [], marca: null, ...over });
const fila = (linhas: LinhaTuss[], total = linhas.length): FilaTuss => ({ total, pagina: 25, linhas });

function abrir() {
  return render(<ProvedorDeAvisos><RevisarTuss /></ProvedorDeAvisos>);
}
beforeEach(() => {
  vi.resetAllMocks();
  m.tussEstado.mockResolvedValue(COM_PLANILHA);
  m.tussFila.mockResolvedValue(fila([linha()]));
  m.tussCandidatos.mockResolvedValue([{ sigtap: "0204030153", nome: "RADIOGRAFIA DE TORAX (PA)", pontuacao: 0.82 }]);
  m.tussBuscarSigtap.mockResolvedValue([]);
});

test("sem a planilha, manda baixar em Dados e não lista nada", async () => {
  m.tussEstado.mockResolvedValue(SEM_PLANILHA);
  abrir();
  expect(await screen.findByText("Tabela TUSS não instalada")).toBeInTheDocument();
  expect(screen.queryByRole("button", { name: "Download" })).toBeNull();
  expect(m.tussFila).not.toHaveBeenCalled();
});

test("aceitar um candidato envia o grau escolhido e recarrega a fila", async () => {
  m.tussAceitar.mockResolvedValue({ ...RESUMO, mapeados: 2, pendentes: 1 });
  abrir();
  await userEvent.click(await screen.findByRole("button", { name: "Revisar 20101015" }));
  expect(await screen.findByText("RADIOGRAFIA DE TORAX (PA)")).toBeInTheDocument();
  expect(screen.getByText(/semelhança 82%/)).toBeInTheDocument();
  await userEvent.selectOptions(screen.getByLabelText("Grau de equivalência"), "4");
  m.tussFila.mockClear();
  await userEvent.click(screen.getByRole("button", { name: "Aceitar 0204030153" }));
  await waitFor(() => expect(m.tussAceitar).toHaveBeenCalledWith("20101015", "0204030153", 4));
  await waitFor(() => expect(m.tussFila).toHaveBeenCalled());
});

test("marcar sem equivalente chama o comando; com par existente fica desativado", async () => {
  m.tussSemEquivalente.mockResolvedValue(RESUMO);
  abrir();
  await userEvent.click(await screen.findByRole("button", { name: "Revisar 20101015" }));
  await userEvent.click(await screen.findByRole("button", { name: "Marcar sem equivalente" }));
  await waitFor(() => expect(m.tussSemEquivalente).toHaveBeenCalledWith("20101015", true));
});

test("código com par mostra o par e não deixa marcar sem equivalente", async () => {
  m.tussFila.mockResolvedValue(fila([linha({ situacao: "mapeado", pares: [{ sigtap: "0204030153", nome: "RADIOGRAFIA DE TORAX (PA)", grau: 3, origem: "ans-2017", data: "2017-04-01" }] })]));
  abrir();
  await userEvent.click(await screen.findByRole("button", { name: "Revisar 20101015" }));
  expect(await screen.findByText(/grau 3 · ANS 2017 · 2017-04-01/)).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Marcar sem equivalente" })).toBeDisabled();
  m.tussRemoverPar.mockResolvedValue(RESUMO);
  await userEvent.click(screen.getByRole("button", { name: "Remover par 0204030153" }));
  await waitFor(() => expect(m.tussRemoverPar).toHaveBeenCalledWith("20101015", "0204030153"));
});

test("sem o SIGTAP carregado avisa e não pede sugestões", async () => {
  m.tussEstado.mockResolvedValue({ ...COM_PLANILHA, sigtap_carregado: false });
  abrir();
  await userEvent.click(await screen.findByRole("button", { name: "Revisar 20101015" }));
  expect(await screen.findAllByText(/Carregue o SIGTAP/)).not.toHaveLength(0);
  expect(m.tussCandidatos).not.toHaveBeenCalled();
});

test("trocar de situação pede a fila certa", async () => {
  abrir();
  await screen.findByText("Radiografia de tórax");
  await userEvent.click(screen.getByRole("button", { name: /Sem equivalente/ }));
  await waitFor(() => expect(m.tussFila).toHaveBeenLastCalledWith("sem-equivalente", "", 0));
});

test("a comunidade sugere outro: mostra o aviso e só grava ao aceitar", async () => {
  m.tussFila.mockResolvedValue(fila([linha({
    situacao: "mapeado",
    pares: [{ sigtap: "0204030153", nome: "RADIOGRAFIA DE TORAX (PA)", grau: 3, origem: "revisao-manual", data: "2026-12-01" }],
    comunidade: { sigtap: "0204030161", nome: "RADIOGRAFIA DE TORAX (PA E LATERAL)", estado: "divergente-ans", usuarios: 9 },
  })]));
  m.tussAceitar.mockResolvedValue(RESUMO);
  abrir();
  await userEvent.click(await screen.findByRole("button", { name: "Revisar 20101015" }));
  expect(await screen.findByText(/A comunidade sugere outro/)).toHaveTextContent(/9 usuários, diverge da ANS/);
  expect(m.tussAceitar).not.toHaveBeenCalled();
  await userEvent.click(screen.getByRole("button", { name: "Aceitar 0204030161" }));
  await waitFor(() => expect(m.tussAceitar).toHaveBeenCalledWith("20101015", "0204030161", null));
});

test("sem chave pública no programa, o botão de carregar consenso não aparece", async () => {
  abrir();
  await screen.findByRole("button", { name: "Salvar minhas correções (votos.csv)" });
  expect(screen.queryByRole("button", { name: "Carregar consenso da comunidade" })).toBeNull();
});

test("salvar minhas correções pede os votos; carregar consenso instala o arquivo", async () => {
  m.tussEstado.mockResolvedValue({ ...COM_PLANILHA, consenso_aceito: true });
  m.tussTexto.mockResolvedValue("co_tuss;co_sigtap;voto;dia;chave\n");
  m.escolherConsensoTuss.mockResolvedValue("D:/consenso.csv");
  m.tussConsensoImportar.mockResolvedValue({ codigos: 4 });
  abrir();
  await userEvent.click(await screen.findByRole("button", { name: "Salvar minhas correções (votos.csv)" }));
  await waitFor(() => expect(m.tussTexto).toHaveBeenCalledWith("votos"));
  await userEvent.click(screen.getByRole("button", { name: "Carregar consenso da comunidade" }));
  await waitFor(() => expect(m.tussConsensoImportar).toHaveBeenCalledWith("D:/consenso.csv"));
  expect(await screen.findByText(/Consenso carregado: 4 código/)).toBeInTheDocument();
});
