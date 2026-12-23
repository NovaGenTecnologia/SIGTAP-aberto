import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { VerArquivo } from "./VerArquivo";
import * as comandos from "../../api/comandos";
import type { ResumoVer } from "../../api/tipos";

vi.mock("../../api/comandos");
const m = vi.mocked(comandos);

const resumo: ResumoVer = {
  nome: "RDMS2609.dbc", formato: "dbc", total: 250, definicao: "RD.DEF", avisos: ["Campo X: tabela FALTA.CNV não encontrada"],
  colunas: [{ nome: "SEXO", tipo: "C", tamanho: 1, decimais: 0, traduzida: true }, { nome: "UF", tipo: "C", tamanho: 2, decimais: 0, traduzida: false }],
  crc: { estado: "confere" },
  cobertura: [{ campo: "SEXO", variavel: "Sexo", tabela: "SEXO.CNV", traduzidos: 240, sem_traducao: 8, vazios: 2, exemplos_sem_traducao: [["X", 8]] }],
  primeira: { deslocamento: 0, linhas: [[{ valor: "M", traducao: "Masculino" }, { valor: "MS", traducao: null }]] },
};

function tela() {
  const c = new QueryClient({ defaultOptions: { queries: { retry: false }, mutations: { retry: false } } });
  return render(<QueryClientProvider client={c}><VerArquivo /></QueryClientProvider>);
}

beforeEach(() => vi.resetAllMocks());

test("sem arquivo, orienta o que fazer", () => {
  tela();
  expect(screen.getByText("Nenhum arquivo aberto")).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Escolher definição (.def)" })).toBeDisabled();
});

test("abre, mostra cobertura, avisos e aviso de tradução não comparada", async () => {
  const u = userEvent.setup();
  m.verEscolher.mockResolvedValueOnce("D:/RDMS2609.dbc").mockResolvedValueOnce("D:/RD.DEF");
  m.verAbrir.mockResolvedValue(resumo);
  tela();
  await u.click(screen.getByRole("button", { name: "Escolher arquivo de dados" }));
  await u.click(await screen.findByRole("button", { name: "Escolher definição (.def)" }));
  expect(await screen.findByText(/250 registros/)).toBeInTheDocument();
  expect(m.verAbrir).toHaveBeenLastCalledWith("D:/RDMS2609.dbc", "D:/RD.DEF");
  expect(screen.getByText(/ainda não foi comparada com uma tabulação do TabWin/)).toBeInTheDocument();
  expect(screen.getByText(/240 traduzidos, 8 sem tradução, 2 vazios/)).toBeInTheDocument();
  expect(screen.getByText(/1 aviso\(s\)/)).toBeInTheDocument();
});

test("mostra o resultado do CRC do DBC: divergência e não gravado", async () => {
  const u = userEvent.setup();
  m.verEscolher.mockResolvedValue("D:/RDMS2609.dbc");
  m.verAbrir.mockResolvedValueOnce({ ...resumo, crc: { estado: "diverge", gravado: 1, calculado: 255 } });
  tela();
  await u.click(screen.getByRole("button", { name: "Escolher arquivo de dados" }));
  expect(await screen.findByRole("alert")).toHaveTextContent(/00000001.*000000FF.*baixe-o de novo/);
});

test("a próxima página pede os registros seguintes", async () => {
  const u = userEvent.setup();
  m.verEscolher.mockResolvedValue("D:/RDMS2609.dbc");
  m.verAbrir.mockResolvedValue({ ...resumo, definicao: null });
  m.verPagina.mockResolvedValue({ deslocamento: 100, linhas: [] });
  tela();
  await u.click(screen.getByRole("button", { name: "Escolher arquivo de dados" }));
  await u.click(await screen.findByRole("button", { name: "Próxima" }));
  expect(m.verPagina).toHaveBeenCalledWith(100);
});

test("erro ao abrir mostra a orientação do programa", async () => {
  const u = userEvent.setup();
  m.verEscolher.mockResolvedValue("D:/x.txt");
  m.verAbrir.mockRejectedValue(new Error("Escolha um arquivo .dbf ou .dbc."));
  tela();
  await u.click(screen.getByRole("button", { name: "Escolher arquivo de dados" }));
  expect(await screen.findByText("Escolha um arquivo .dbf ou .dbc.")).toBeInTheDocument();
});

test("confere os códigos e diz o que não pôde conferir", async () => {
  const u = userEvent.setup();
  m.verEscolher.mockResolvedValue("D:/SPMS2607.dbc");
  m.verAbrir.mockResolvedValue({ ...resumo, definicao: null });
  m.verConferir.mockResolvedValue({
    competencia: "202607", origem_competencia: "do arquivo", sigtap_carregado: true, ufs_cnes: [],
    campos: [{ campo: "SP_PROCREA", dominio: "procedimento", conferidos: 100, existentes: 97, inexistentes: 3, vazios: 0, exemplos_inexistentes: [["0000000000", 3]] }],
  });
  tela();
  await u.click(screen.getByRole("button", { name: "Escolher arquivo de dados" }));
  await u.click(await screen.findByRole("button", { name: "Conferir códigos com SIGTAP e CNES" }));
  expect(await screen.findByText(/97 encontrados, 3 não encontrados, 0 vazios/)).toBeInTheDocument();
  expect(screen.getByText(/não encontrados: 0000000000 \(3\)/)).toBeInTheDocument();
  expect(screen.getByText(/vigentes no SIGTAP 202607 \(lida do próprio arquivo\)/)).toBeInTheDocument();
  expect(screen.getByText(/nenhum CNES está carregado/)).toBeInTheDocument();
});

test("dicionário: lista só os campos com descrição e a fonte; sem descrição, não aparece", async () => {
  const u = userEvent.setup();
  m.verEscolher.mockResolvedValue("D:/PAMS2609.dbc");
  m.verAbrir.mockResolvedValue({
    ...resumo,
    colunas: [
      { nome: "PA_INDICA", tipo: "C", tamanho: 1, decimais: 0, traduzida: false, descricao: "Situação da produção.", fonte: "INDICA.cnv" },
      { nome: "PA_FLER", tipo: "C", tamanho: 1, decimais: 0, traduzida: false, descricao: null, fonte: null },
    ],
    primeira: { deslocamento: 0, linhas: [[{ valor: "5", traducao: null }, { valor: "0", traducao: null }]] },
  });
  tela();
  await u.click(screen.getByRole("button", { name: "Escolher arquivo de dados" }));
  expect(await screen.findByText(/1 de 2 com descrição oficial/)).toBeInTheDocument();
  expect(screen.getByText(/Situação da produção\./)).toBeInTheDocument();
  expect(screen.getByText(/fonte: INDICA\.cnv/)).toBeInTheDocument();
  expect(screen.queryByText(/PA_FLER:/)).not.toBeInTheDocument();
});
