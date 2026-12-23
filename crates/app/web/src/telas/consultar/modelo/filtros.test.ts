import { FILTROS_NA_ROTA_VAZIOS } from "../../../shell/rotas";
import { paraFiltrosDaBusca, textoDosLigados } from "./filtros";

test("sem Só favoritos não restringe por código", () => {
  expect(paraFiltrosDaBusca({ ...FILTROS_NA_ROTA_VAZIOS, complexidade: ["2"] }, ["0301010072"])).toEqual({
    tipo: [], complexidade: ["2"], instrumento: [], grupo: [], forma: [], codigos: null, ligados: [],
  });
});

test("com Só favoritos manda os códigos; sem favoritos manda a lista vazia (nada passa)", () => {
  expect(paraFiltrosDaBusca({ ...FILTROS_NA_ROTA_VAZIOS, fav: true }, ["0301010072"]).codigos).toEqual(["0301010072"]);
  expect(paraFiltrosDaBusca({ ...FILTROS_NA_ROTA_VAZIOS, fav: true }, []).codigos).toEqual([]);
});

test("a consulta reversa vira ligados com a tabela de apoio; tipo desconhecido é ignorado", () => {
  const f = paraFiltrosDaBusca({ ...FILTROS_NA_ROTA_VAZIOS, ligado: ["cbo:225125", "serv:145001", "xx:1"] }, []);
  expect(f.ligados).toEqual([{ tabela: "tb_ocupacao", codigo: "225125" }, { tabela: "tb_servico_classificacao", codigo: "145001" }]);
});

test("as relações novas da consulta reversa vão ao servidor com o nome certo, e o SIA/SIH guarda o prefixo do tipo", () => {
  const f = paraFiltrosDaBusca({
    ...FILTROS_NA_ROTA_VAZIOS,
    ligado: ["leito:01", "regra:0012", "rede:03", "renases:R1", "incr:0802", "exige:0802", "orig:0301010072", "origde:0301010072", "siasih:A:0101010010"],
  }, []);
  expect((f.ligados ?? []).map((l) => l.tabela)).toEqual([
    "tb_tipo_leito", "tb_regra_condicionada", "tb_componente_rede", "tb_renases",
    "incremento", "exige_habilitacao", "origem", "origem_de", "sia_sih",
  ]);
  expect(f.ligados?.[8]).toEqual({ tabela: "sia_sih", codigo: "A:0101010010" });
});

test("textoDosLigados diz qual filtro Ligado a vale no cabeçalho impresso", () => {
  expect(textoDosLigados([])).toBe("");
  expect(textoDosLigados(["cbo:225125"])).toBe(" (ligados a CBO 225125)");
});
