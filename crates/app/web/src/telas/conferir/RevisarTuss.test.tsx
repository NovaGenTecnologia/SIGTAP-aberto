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

test("sem a planilha, oferece baixar e importar e não lista nada", async () => {
  m.tussEstado.mockResolvedValue(SEM_PLANILHA);
  abrir();
  expect(await screen.findByText(/Não instalada/)).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Baixar da ANS" })).toBeInTheDocument();
  expect(m.tussFila).not.toHaveBeenCalled();
});

test("baixar da ANS instala, atualiza o estado e carrega a fila", async () => {
  m.tussEstado.mockResolvedValueOnce(SEM_PLANILHA).mockResolvedValue(COM_PLANILHA);
  m.tussBaixar.mockResolvedValue({ codigos: 3, vigentes: 3 });
  abrir();
  await userEvent.click(await screen.findByRole("button", { name: "Baixar da ANS" }));
  expect(await screen.findByText(/3 códigos vigentes: 1 com par/)).toBeInTheDocument();
  expect(m.tussBaixar).toHaveBeenCalledWith(undefined);
  expect(await screen.findByText("Radiografia de tórax")).toBeInTheDocument();
});

test("portal bloqueado mostra a orientação e deixa importar a planilha", async () => {
  m.tussEstado.mockResolvedValueOnce(SEM_PLANILHA).mockResolvedValue(COM_PLANILHA);
  m.tussBaixar.mockRejectedValue("O portal da ANS recusou o acesso automático (HTTP 403). Alternativa: baixe o ZIP.");
  m.escolherPlanilhaTuss.mockResolvedValue("D:/Downloads/tuss22.xlsx");
  m.tussImportar.mockResolvedValue({ codigos: 3, vigentes: 3 });
  abrir();
  await userEvent.click(await screen.findByRole("button", { name: "Baixar da ANS" }));
  expect(await screen.findByRole("alert")).toHaveTextContent("recusou o acesso automático");
  await userEvent.click(screen.getByRole("button", { name: "Importar planilha…" }));
  await waitFor(() => expect(m.tussImportar).toHaveBeenCalledWith("D:/Downloads/tuss22.xlsx"));
  expect(await screen.findByText("Radiografia de tórax")).toBeInTheDocument();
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
