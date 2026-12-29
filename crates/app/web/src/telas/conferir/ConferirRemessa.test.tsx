import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { ProvedorDeAvisos } from "../../componentes/base/Avisos";
import * as comandos from "../../api/comandos";
import type { ResultadoDaConferencia } from "../../api/tipos";
import { ConferirRemessa } from "./ConferirRemessa";

vi.mock("../../api/comandos");
const m = vi.mocked(comandos);

const resultado = (over: Partial<ResultadoDaConferencia> = {}): ResultadoDaConferencia => ({
  arquivo: "x.txt", tipo: "bpa", tamanho_bytes: 1000, cruzou_sigtap: true, texto: "RELATORIO",
  relatorio: { leiaute: "BPA (Boletim de Produção Ambulatorial)", competencia: "202608", linhas: 120, achados: [
    { regra: "SIG-002", severidade: "erro", estado: "nao_confirmada", titulo: "Procedimento não admitido neste instrumento de registro", orientacao: "Registre-o pelo instrumento correto.",
      moterro: null, registro: "03", campo: "prd-pa (27-36)", ocorrencias: 12, exemplos: [5, 9], detalhe: null },
    { regra: "SIG-003", severidade: "advertencia", estado: "nao_confirmada", titulo: "CBO do profissional não habilitado", orientacao: "Confira o profissional.",
      moterro: null, registro: "02", campo: "prd-cbo (16-21)", ocorrencias: 3, exemplos: [2], detalhe: null },
  ] },
  ...over,
});

function abrir() {
  return render(<ProvedorDeAvisos><ConferirRemessa /></ProvedorDeAvisos>);
}
beforeEach(() => vi.resetAllMocks());

test("sem arquivo, explica o que fazer e não confere nada", () => {
  abrir();
  expect(screen.getByText("Não confirmada")).toBeInTheDocument();
  expect(screen.getByText(/Nenhum arquivo conferido ainda/)).toBeInTheDocument();
  expect(m.conferirArquivo).not.toHaveBeenCalled();
});

test("mostra o relatório com gravidade, onde e o que fazer, e sinaliza regra não confirmada", async () => {
  m.escolherArquivoRemessa.mockResolvedValue("D:/hospital/BPA.TXT");
  m.conferirArquivo.mockResolvedValue(resultado());
  abrir();
  await userEvent.click(screen.getByRole("button", { name: "Escolher arquivo…" }));
  await screen.findByText("SIG-002");
  expect(m.conferirArquivo).toHaveBeenCalledWith("D:/hospital/BPA.TXT", "auto");
  expect(screen.getByText("linha tipo 03 · campo prd-pa (27-36)")).toBeInTheDocument();
  expect(screen.getByText(/12 ocorrências · linhas 5, 9 e outras/)).toBeInTheDocument();
  expect(screen.getByText("Registre-o pelo instrumento correto.")).toBeInTheDocument();
  expect(screen.getByText(/Todas as regras abaixo estão não confirmadas/)).toBeInTheDocument();
  expect(screen.getByText(/12 erro\(s\) para corrigir/)).toBeInTheDocument();
});

test("sem erros diz que não achou nada pelas regras desta versão", async () => {
  m.escolherArquivoRemessa.mockResolvedValue("D:/x.txt");
  m.conferirArquivo.mockResolvedValue(resultado({ relatorio: { leiaute: "APAC", competencia: "202608", linhas: 5, achados: [] } }));
  abrir();
  await userEvent.click(screen.getByRole("button", { name: "Escolher arquivo…" }));
  await screen.findByText(/Nenhum erro pelas regras desta versão/);
  expect(screen.getByText("Nada a mostrar neste filtro.")).toBeInTheDocument();
});

test("avisa quando o SIGTAP da competência não está carregado", async () => {
  m.escolherArquivoRemessa.mockResolvedValue("D:/x.txt");
  m.conferirArquivo.mockResolvedValue(resultado({ cruzou_sigtap: false }));
  abrir();
  await userEvent.click(screen.getByRole("button", { name: "Escolher arquivo…" }));
  await screen.findByText(/Sem cruzamento com o SIGTAP/);
});

test("avisa quando nenhum CNES de UF foi importado", async () => {
  m.escolherArquivoRemessa.mockResolvedValue("D:/x.txt");
  m.conferirArquivo.mockResolvedValue(resultado({ cruzou_cnes: false }));
  abrir();
  await userEvent.click(screen.getByRole("button", { name: "Escolher arquivo…" }));
  await screen.findByText(/Sem cruzamento com o CNES/);
});

test("desistir da janela de arquivo não confere nem mostra erro", async () => {
  m.escolherArquivoRemessa.mockResolvedValue(null);
  abrir();
  await userEvent.click(screen.getByRole("button", { name: "Escolher arquivo…" }));
  await waitFor(() => expect(m.escolherArquivoRemessa).toHaveBeenCalled());
  expect(m.conferirArquivo).not.toHaveBeenCalled();
  expect(screen.queryByRole("alert")).toBeNull();
});

test("erro do programa aparece com a orientação", async () => {
  m.escolherArquivoRemessa.mockResolvedValue("D:/x.txt");
  m.conferirArquivo.mockRejectedValue(new Error("Não reconheci o arquivo: confira se é o arquivo certo."));
  abrir();
  await userEvent.click(screen.getByRole("button", { name: "Escolher arquivo…" }));
  expect(await screen.findByRole("alert")).toHaveTextContent("Não reconheci o arquivo");
});

test("salvar relatório manda o texto do programa e usa nome sem o do arquivo original", async () => {
  m.escolherArquivoRemessa.mockResolvedValue("D:/PACIENTES_JOAO.txt");
  m.conferirArquivo.mockResolvedValue(resultado());
  m.salvarRelatorio.mockResolvedValue("D:/rel.txt");
  abrir();
  await userEvent.click(screen.getByRole("button", { name: "Escolher arquivo…" }));
  await screen.findByText("SIG-002");
  await userEvent.click(screen.getByRole("button", { name: "Salvar relatório (.txt)" }));
  expect(m.salvarRelatorio).toHaveBeenCalledWith("conferencia-bpa-202608", "RELATORIO");
});

test("vários arquivos: confere um a um, resume e um arquivo ruim não derruba os outros", async () => {
  m.escolherArquivosRemessa.mockResolvedValue(["D:/h/BPA1.TXT", "D:/h/RUIM.TXT", "D:/h/APAC1.TXT"]);
  m.conferirArquivo
    .mockResolvedValueOnce(resultado())
    .mockRejectedValueOnce("Não reconheci o arquivo.")
    .mockResolvedValueOnce(resultado({ tipo: "apac", relatorio: { leiaute: "APAC", competencia: "202608", linhas: 5, achados: [] } }));
  abrir();
  await userEvent.click(screen.getByRole("button", { name: "Conferir vários arquivos…" }));
  const resumo = await screen.findByRole("region", { name: "Resumo dos arquivos conferidos" });
  await waitFor(() => expect(m.conferirArquivo).toHaveBeenCalledTimes(3));
  expect(m.conferirArquivo).toHaveBeenNthCalledWith(2, "D:/h/RUIM.TXT", "auto");
  expect(await screen.findByText("Não reconheci o arquivo.")).toBeInTheDocument();
  expect(resumo).toHaveTextContent("BPA1.TXT");
  const porRegra = await screen.findByRole("region", { name: "Resumo por regra de todos os arquivos" });
  expect(porRegra).toHaveTextContent("SIG-002");
  expect(porRegra).toHaveTextContent("1 de 2");
  expect(screen.getByRole("button", { name: "Exportar resumo do lote" })).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Exportar lote por arquivo e regra" })).toBeInTheDocument();
  expect(within(porRegra).getByText(/Conferência de 2 arquivos\. Relatório do SIGTAP Aberto \(programa não oficial/)).toBeInTheDocument();
  const imprimir = vi.spyOn(window, "print").mockImplementation(() => {});
  await userEvent.click(screen.getByRole("button", { name: "Imprimir resumo do lote" }));
  expect(imprimir).toHaveBeenCalledTimes(1);
  await userEvent.click(screen.getByRole("button", { name: "Ver relatório de BPA1.TXT" }));
  expect(await within(await screen.findByRole("region", { name: "Achados da conferência" })).findByText("SIG-002")).toBeInTheDocument();
});

test("vários arquivos: desistir da janela não confere nada", async () => {
  m.escolherArquivosRemessa.mockResolvedValue([]);
  abrir();
  await userEvent.click(screen.getByRole("button", { name: "Conferir vários arquivos…" }));
  await waitFor(() => expect(m.escolherArquivosRemessa).toHaveBeenCalled());
  expect(m.conferirArquivo).not.toHaveBeenCalled();
});

test("CIHA: diz que só confere a estrutura e não culpa o SIGTAP não carregado", async () => {
  m.escolherArquivoRemessa.mockResolvedValue("D:/x.txt");
  m.conferirArquivo.mockResolvedValue(resultado({ tipo: "ciha", cruzou_sigtap: false, cruzou_cnes: false, relatorio: { leiaute: "CIHA", competencia: "202608", linhas: 3, achados: [] } }));
  abrir();
  await userEvent.click(screen.getByRole("button", { name: "Escolher arquivo…" }));
  await screen.findByText(/conferida só pela estrutura do arquivo/);
  expect(screen.queryByText(/competência do arquivo não está carregada/)).not.toBeInTheDocument();
  expect(screen.queryByText(/Sem cruzamento com o CNES/)).not.toBeInTheDocument();
});

test("Imprimir relatório chama a impressão e traz a linha de fonte para o papel", async () => {
  m.escolherArquivoRemessa.mockResolvedValue("D:/x.txt");
  m.conferirArquivo.mockResolvedValue(resultado());
  const imprimir = vi.spyOn(window, "print").mockImplementation(() => {});
  abrir();
  await userEvent.click(screen.getByRole("button", { name: "Escolher arquivo…" }));
  await screen.findByText("SIG-002");
  expect(screen.getByText(/Relatório do SIGTAP Aberto \(programa não oficial/)).toBeInTheDocument();
  await userEvent.click(screen.getByRole("button", { name: "Imprimir relatório" }));
  expect(imprimir).toHaveBeenCalledTimes(1);
});

test("mostra quanto a tabela SIGTAP paga, com o aviso, quando o arquivo é BPA ou APAC cruzado", async () => {
  m.escolherArquivoRemessa.mockResolvedValue("D:/hospital/BPA.TXT");
  m.conferirArquivo.mockResolvedValue(resultado({ valor: {
    tipo: "bpa", linhas_ignoradas: 2,
    simulacao: { competencia: "202608", total_ambulatorial: 123456, total_hospitalar: 0, por_financiamento: { "01": 123456 }, nao_encontrados: ["0000000000"], aviso: "Conta feita só com os valores da tabela SIGTAP.", itens: [{ codigo: "0305010034", fora_do_total: "O SIGTAP não admite este procedimento em BPA/APAC (SIG-002): não entra no total." }] },
  } }));
  abrir();
  await userEvent.click(screen.getByRole("button", { name: "Escolher arquivo…" }));
  const bloco = await screen.findByRole("region", { name: /Quanto a tabela SIGTAP paga/ });
  expect(within(bloco).getAllByText(/1\.234,56/)).toHaveLength(2); // SA e financiamento; sem total somado
  expect(within(bloco).getByText(/0305010034: O SIGTAP não admite/)).toBeInTheDocument();
  expect(within(bloco).queryByText(/Hospitalar/)).toBeNull();
  expect(within(bloco).getByText(/sem vigência nesta competência/)).toBeInTheDocument();
  expect(within(bloco).getByText(/2 linha\(s\) sem procedimento/)).toBeInTheDocument();
  expect(within(bloco).getByText(/Conta feita só com os valores/)).toBeInTheDocument();
});

test("APAC com parte das unidades secundárias da regra 0009: mostra quantas ficaram fora do total", async () => {
  m.escolherArquivoRemessa.mockResolvedValue("D:/hospital/APAC.TXT");
  m.conferirArquivo.mockResolvedValue(resultado({ valor: {
    tipo: "apac", linhas_ignoradas: 0,
    simulacao: { competencia: "202608", total_ambulatorial: 21069, total_hospitalar: 0, por_financiamento: { "04": 21069 }, nao_encontrados: [], aviso: "Conta feita só com os valores da tabela SIGTAP.", itens: [{ codigo: "0201010160", quantidade: 3, quantidade_sem_valor_regra_0009: 1, fora_do_total: null }] },
  } }));
  abrir();
  await userEvent.click(screen.getByRole("button", { name: "Escolher arquivo…" }));
  const bloco = await screen.findByRole("region", { name: /Quanto a tabela SIGTAP paga/ });
  expect(within(bloco).getByText(/parte das unidades fora do total/)).toBeInTheDocument();
  expect(within(bloco).getByText("0201010160: 1 de 3 unidade(s) sem valor.")).toBeInTheDocument();
  expect(within(bloco).queryByText(/ficaram fora do total:/)).toBeNull();
});

test("APAC sem principal informado ou sem corpo: o bloco avisa que a regra dos secundários não foi verificada", async () => {
  m.escolherArquivoRemessa.mockResolvedValue("D:/hospital/APAC.TXT");
  m.conferirArquivo.mockResolvedValue(resultado({ valor: {
    tipo: "apac", linhas_ignoradas: 0, apac_sem_principal: 2, apac_sem_corpo: 1,
    simulacao: { competencia: "202608", total_ambulatorial: 25000, total_hospitalar: 0, por_financiamento: { "04": 25000 }, nao_encontrados: [], aviso: "Conta feita só com os valores da tabela SIGTAP.", itens: [] },
  } }));
  abrir();
  await userEvent.click(screen.getByRole("button", { name: "Escolher arquivo…" }));
  const bloco = await screen.findByRole("region", { name: /Quanto a tabela SIGTAP paga/ });
  expect(within(bloco).getByRole("alert")).toHaveTextContent(/2 APAC sem procedimento principal e 1 sem corpo/);
  expect(within(bloco).getByRole("alert")).toHaveTextContent(/pode estar acima do que a tabela paga/);
});

test("sem valor (RAAS, CIHA ou competência não carregada), o bloco não aparece", async () => {
  m.escolherArquivoRemessa.mockResolvedValue("D:/hospital/BPA.TXT");
  m.conferirArquivo.mockResolvedValue(resultado({ valor: null }));
  abrir();
  await userEvent.click(screen.getByRole("button", { name: "Escolher arquivo…" }));
  await screen.findByText("SIG-002");
  expect(screen.queryByRole("region", { name: /Quanto a tabela SIGTAP paga/ })).toBeNull();
});

test("mostra o nome do arquivo no cartão do resultado", async () => {
  m.escolherArquivoRemessa.mockResolvedValue("D:/hospital/BPA-10.TXT");
  m.conferirArquivo.mockResolvedValue(resultado({ arquivo: "BPA-10.TXT" }));
  abrir();
  await userEvent.click(screen.getByRole("button", { name: "Escolher arquivo…" }));
  await screen.findByText("SIG-002");
  expect(screen.getByText("BPA-10.TXT")).toBeInTheDocument();
});

test("arquivo novo que falha não deixa o resultado do anterior na tela", async () => {
  m.escolherArquivoRemessa.mockResolvedValueOnce("D:/BPA-10.TXT").mockResolvedValueOnce("D:/lixo.txt");
  m.conferirArquivo.mockResolvedValueOnce(resultado({ arquivo: "BPA-10.TXT" })).mockRejectedValueOnce("Arquivo não reconhecido.");
  abrir();
  await userEvent.click(screen.getByRole("button", { name: "Escolher arquivo…" }));
  await screen.findByText("SIG-002");
  await userEvent.click(screen.getByRole("button", { name: "Conferir outro arquivo" }));
  await screen.findByText(/Arquivo não reconhecido/);
  expect(screen.queryByText("SIG-002")).not.toBeInTheDocument();
  expect(screen.queryByText("BPA-10.TXT")).not.toBeInTheDocument();
});

test("arquivo sem linhas não diz que está sem erros", async () => {
  m.escolherArquivoRemessa.mockResolvedValue("D:/vazio.txt");
  m.conferirArquivo.mockResolvedValue(resultado({ arquivo: "vazio.txt", relatorio: { leiaute: "BPA", competencia: null, linhas: 0, achados: [] } }));
  abrir();
  await userEvent.click(screen.getByRole("button", { name: "Escolher arquivo…" }));
  await screen.findByText(/não tem linhas: nada foi conferido/);
  expect(screen.queryByText(/Nenhum erro pelas regras/)).not.toBeInTheDocument();
});
