import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { QueryClientProvider, QueryClient } from "@tanstack/react-query";
import { Shell } from "./Shell";
import { ProvedorDaSessao } from "./sessao";
import { ProvedorDeAvisos } from "../componentes/base/Avisos";
import { TarefasProvider } from "../dados/TarefasProvider";
import * as comandos from "../api/comandos";
import * as eventos from "../api/eventos";

vi.mock("../api/comandos");
vi.mock("../api/eventos");
const m = vi.mocked(comandos);
const ev = vi.mocked(eventos);

const COMP = (c: string) => ({ competencia: c, rotulo: `${c.slice(4)}/${c.slice(0, 4)}`, arquivo: "", versao: null, publicado_em: "05/10/2026 09:50", sha256: "" });
const situacaoOk = { primeira_execucao: false, bloqueio: null, competencias: [COMP("202609")], territorio: {}, pasta_dados: "", ocupado: false, recuperacao: null, tarefas: [] };
const cnesOk = { minha: { uf: "MS", cnes: "2654504", nome: "Hospital Regional" }, unidades: [], ufs: [{ uf: "MS" }], ufs_disponiveis: ["MS"], terceiros: [] };
const dadosNovos = { novos: [{ competencia: "202610", motivo: "nova" as const, tamanho: 2_000_000 }], escopo: "2", bytes: 2_000_000 };
const cnesNovo = { novas: [{ uf: "MS", atual: "202609", nova: "202610", bytes: 5_000_000 }], erro: null };
const programaNovo = { atual: "0.3.7", automatica: true, nova: { versao: "0.3.8", pagina: "https://github.com/x/y/releases/tag/v0.3.8", notas: "Notas.", zip_tamanho: 9_000_000 } };

function montar() {
  const cliente = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={cliente}>
      <ProvedorDeAvisos><TarefasProvider><ProvedorDaSessao><Shell><p>conteúdo</p></Shell></ProvedorDaSessao></TarefasProvider></ProvedorDeAvisos>
    </QueryClientProvider>,
  );
}
const passar = (ms: number) => act(async () => { await vi.advanceTimersByTimeAsync(ms); });

beforeEach(() => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  vi.resetAllMocks();
  window.location.hash = "#/painel";
  ev.ouvirProgresso.mockResolvedValue(() => {});
  ev.ouvirFimTarefa.mockResolvedValue(() => {});
  ev.ouvirPedidoDeFechar.mockResolvedValue(() => {});
  m.situacao.mockResolvedValue(situacaoOk);
  m.cnesSituacao.mockResolvedValue(cnesOk as never);
  m.verificarDados.mockResolvedValue(dadosNovos);
  m.cnesVerificar.mockResolvedValue(cnesNovo);
  m.consultarAtualizacao.mockResolvedValue(programaNovo);
});
afterEach(() => { vi.useRealTimers(); });

test("confere só 5 s depois de abrir e mostra a contagem no topo, sem baixar nada", async () => {
  montar();
  await screen.findByRole("navigation", { name: "Principal" });
  expect(m.verificarDados).not.toHaveBeenCalled();
  await passar(5100);
  expect(await screen.findByRole("button", { name: /Atualizações: 3 disponível/ })).toBeInTheDocument();
  expect(m.verificarDados).toHaveBeenCalledTimes(1);
  expect(m.cnesVerificar).toHaveBeenCalledTimes(1);
  expect(m.consultarAtualizacao).toHaveBeenCalledTimes(1);
  expect(m.baixar).not.toHaveBeenCalled();
  expect(m.cnesBaixar).not.toHaveBeenCalled();
  expect(m.atualizarPrograma).not.toHaveBeenCalled();
});

test("confere de novo a cada 6 horas", async () => {
  montar();
  await screen.findByRole("navigation", { name: "Principal" });
  await passar(5100);
  await waitFor(() => expect(m.verificarDados).toHaveBeenCalledTimes(1));
  await passar(6 * 60 * 60 * 1000 + 100);
  await waitFor(() => expect(m.verificarDados).toHaveBeenCalledTimes(2));
});

test("na primeira execução não confere os servidores do DATASUS", async () => {
  m.situacao.mockResolvedValue({ ...situacaoOk, primeira_execucao: true });
  montar();
  await screen.findByRole("navigation", { name: "Principal" });
  await passar(5100);
  expect(m.verificarDados).not.toHaveBeenCalled();
  expect(m.cnesVerificar).not.toHaveBeenCalled();
});

test("tudo em dia: sem ícone no topo, e o painel diz que está em dia", async () => {
  m.verificarDados.mockResolvedValue({ novos: [], escopo: null, bytes: 0 });
  m.cnesVerificar.mockResolvedValue({ novas: [], erro: null });
  m.consultarAtualizacao.mockResolvedValue({ atual: "0.3.7", nova: null, automatica: true });
  const u = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
  montar();
  await screen.findByRole("navigation", { name: "Principal" });
  await passar(5100);
  await waitFor(() => expect(m.consultarAtualizacao).toHaveBeenCalled());
  expect(screen.queryByRole("button", { name: /Atualizações:/ })).not.toBeInTheDocument();
  await u.click(screen.getByRole("button", { name: "Mais" }));
  await u.click(await screen.findByRole("menuitem", { name: "Atualizações" }));
  expect(await screen.findByText("Tudo em dia.")).toBeInTheDocument();
});

const popupDeDados = () => screen.getByRole("status", { name: "Atualizações de dados disponíveis" });
const popupDoPrograma = () => screen.getByRole("status", { name: "Versão nova do programa" });

test("o popup do canto lista as novidades e nada baixa antes do clique", async () => {
  m.producaoSituacao.mockResolvedValue({ ufs: [{ uf: "MS" }], manter_brutos: false } as never);
  m.producaoVerificar.mockResolvedValue({ novas: [{ uf: "MS", nova: "202610", meses: 2, bytes: 7_000_000, tipos: ["PA", "RD"] }], erro: null });
  montar();
  await screen.findByRole("navigation", { name: "Principal" });
  await passar(5100);
  const popup = await screen.findByRole("status", { name: "Atualizações de dados disponíveis" });
  expect(popup).toHaveTextContent(/SIGTAP: 10\/2026 nova/);
  expect(popup).toHaveTextContent(/CNES de MS/);
  expect(popup).toHaveTextContent(/SIA e SIH de MS/);
  expect(popupDoPrograma()).toHaveTextContent(/Versão 0.3.8/);
  expect(m.baixar).not.toHaveBeenCalled();
  expect(m.cnesBaixar).not.toHaveBeenCalled();
  expect(m.producaoBaixar).not.toHaveBeenCalled();
  expect(m.atualizarPrograma).not.toHaveBeenCalled();
});

test("Atualizar no popup de dados baixa SIGTAP, CNES e produção; o programa fica de fora", async () => {
  m.producaoSituacao.mockResolvedValue({ ufs: [{ uf: "MS" }], manter_brutos: false } as never);
  m.producaoVerificar.mockResolvedValue({ novas: [{ uf: "MS", nova: "202610", meses: 2, bytes: 7_000_000, tipos: ["PA"] }], erro: null });
  m.baixar.mockResolvedValue(undefined);
  m.cnesBaixar.mockResolvedValue(undefined);
  m.producaoBaixar.mockResolvedValue(undefined);
  const u = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
  montar();
  await screen.findByRole("navigation", { name: "Principal" });
  await passar(5100);
  await screen.findByRole("status", { name: "Atualizações de dados disponíveis" });
  await u.click(within(popupDeDados()).getByRole("button", { name: "Atualizar" }));
  await waitFor(() => expect(m.baixar).toHaveBeenCalledWith({ sigtap: "2", territorio: false }, undefined));
  await waitFor(() => expect(m.cnesBaixar).toHaveBeenCalledWith("MS", { competencia: "202610", quando: undefined }));
  await waitFor(() => expect(m.producaoBaixar).toHaveBeenCalledWith({ uf: "MS", meses: 2, confirmado: true }, undefined));
  expect(m.atualizarPrograma).not.toHaveBeenCalled();
  await waitFor(() => expect(screen.queryByRole("status", { name: "Atualizações de dados disponíveis" })).not.toBeInTheDocument());
});

test("TUSS 22 nova aparece no popup e o Atualizar baixa só ela quando não há outra novidade", async () => {
  m.verificarDados.mockResolvedValue(null as never);
  m.cnesVerificar.mockResolvedValue({ novas: [], erro: null });
  m.tussVerificar.mockResolvedValue({ nova: "202612", atual: "202611" });
  m.tussBaixar.mockResolvedValue({ codigos: 3, vigentes: 3 });
  const u = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
  montar();
  await screen.findByRole("navigation", { name: "Principal" });
  await passar(5100);
  const popup = await screen.findByRole("status", { name: "Atualizações de dados disponíveis" });
  expect(popup).toHaveTextContent(/TUSS 22: versão 12\/2026/);
  expect(m.tussBaixar).not.toHaveBeenCalled();
  await u.click(within(popup).getByRole("button", { name: "Atualizar" }));
  await waitFor(() => expect(m.tussBaixar).toHaveBeenCalledTimes(1));
});

test("Consenso da comunidade novo aparece no popup e o Atualizar baixa", async () => {
  m.verificarDados.mockResolvedValue(null as never);
  m.cnesVerificar.mockResolvedValue({ novas: [], erro: null });
  m.tussConsensoVerificar.mockResolvedValue({ nova: "7", atual: "6" });
  m.tussConsensoBaixar.mockResolvedValue({ codigos: 3 });
  const u = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
  montar();
  await screen.findByRole("navigation", { name: "Principal" });
  await passar(5100);
  const popup = await screen.findByRole("status", { name: "Atualizações de dados disponíveis" });
  expect(popup).toHaveTextContent(/Consenso da comunidade TUSS × SIGTAP: série 7/);
  expect(m.tussConsensoBaixar).not.toHaveBeenCalled();
  await u.click(within(popup).getByRole("button", { name: "Atualizar" }));
  await waitFor(() => expect(m.tussConsensoBaixar).toHaveBeenCalledTimes(1));
});

test("XSD do TISS novo aparece no popup e o Atualizar baixa", async () => {
  m.verificarDados.mockResolvedValue(null as never);
  m.cnesVerificar.mockResolvedValue({ novas: [], erro: null });
  m.tissXsdVerificar.mockResolvedValue({ nova: "202611", atual: "202511" });
  m.tissXsdBaixar.mockResolvedValue({ instalado: true } as never);
  const u = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
  montar();
  await screen.findByRole("navigation", { name: "Principal" });
  await passar(5100);
  const popup = await screen.findByRole("status", { name: "Atualizações de dados disponíveis" });
  expect(popup).toHaveTextContent(/XSD do TISS: versão 11\/2026/);
  expect(m.tissXsdBaixar).not.toHaveBeenCalled();
  await u.click(within(popup).getByRole("button", { name: "Atualizar" }));
  await waitFor(() => expect(m.tissXsdBaixar).toHaveBeenCalledTimes(1));
});

test("Agora não esconde o popup sem baixar nada", async () => {
  const u = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
  montar();
  await screen.findByRole("navigation", { name: "Principal" });
  await passar(5100);
  await screen.findByRole("status", { name: "Atualizações de dados disponíveis" });
  await u.click(within(popupDeDados()).getByRole("button", { name: "Agora não" }));
  expect(screen.queryByRole("status", { name: "Atualizações de dados disponíveis" })).not.toBeInTheDocument();
  expect(m.baixar).not.toHaveBeenCalled();
  expect(m.cnesBaixar).not.toHaveBeenCalled();
});

test("Atualizar o programa pede confirmação antes de trocar o executável", async () => {
  m.atualizarPrograma.mockResolvedValue(undefined);
  const u = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
  montar();
  await screen.findByRole("navigation", { name: "Principal" });
  await passar(5100);
  await screen.findByRole("status", { name: "Versão nova do programa" });
  await u.click(within(popupDoPrograma()).getByRole("button", { name: "Atualizar" }));
  expect(m.atualizarPrograma).not.toHaveBeenCalled();
  await u.click(await screen.findByRole("button", { name: "Atualizar" }));
  expect(screen.getByRole("group", { name: /Atualizar para a versão 0.3.8/ })).toBeInTheDocument();
  expect(m.atualizarPrograma).not.toHaveBeenCalled();
  await u.click(screen.getByRole("button", { name: "Atualizar e reabrir" }));
  await waitFor(() => expect(m.atualizarPrograma).toHaveBeenCalledTimes(1));
});

test("programa fora do Windows: o painel leva à página do lançamento, sem trocar o executável", async () => {
  m.consultarAtualizacao.mockResolvedValue({ ...programaNovo, automatica: false });
  m.abrirSite.mockResolvedValue(undefined);
  const u = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
  montar();
  await screen.findByRole("navigation", { name: "Principal" });
  await passar(5100);
  await screen.findByRole("status", { name: "Versão nova do programa" });
  await u.click(within(popupDoPrograma()).getByRole("button", { name: "Atualizar" }));
  await u.click(await screen.findByRole("button", { name: "Ver a versão" }));
  expect(m.abrirSite).toHaveBeenCalledWith(programaNovo.nova.pagina);
  expect(m.atualizarPrograma).not.toHaveBeenCalled();
});

test("o contador do topo não conta o que já está baixando", async () => {
  let progresso: (p: never) => void = () => {};
  ev.ouvirProgresso.mockImplementation(async (cb) => { progresso = cb as never; return () => {}; });
  m.baixar.mockResolvedValue(undefined);
  m.cnesBaixar.mockResolvedValue(undefined);
  const u = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
  montar();
  await screen.findByRole("navigation", { name: "Principal" });
  await passar(5100);
  await screen.findByRole("button", { name: /Atualizações: 3 disponível/ });
  await u.click(within(popupDeDados()).getByRole("button", { name: "Atualizar" }));
  await act(async () => { progresso({ fonte: "sigtap", tarefa: 1, rotulo: "SIGTAP", fase: "baixando", progresso: { resumo: "r", mensagem: "m", fracao: 0.1, indeterminado: false } } as never); });
  // SIGTAP e CNES em andamento: sobra só o programa.
  expect(await screen.findByRole("button", { name: /Atualizações: 1 disponível/ })).toBeInTheDocument();
});
