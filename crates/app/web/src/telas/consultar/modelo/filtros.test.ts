import { FILTROS_NA_ROTA_VAZIOS } from "../../../shell/rotas";
import { paraFiltrosDaBusca } from "./filtros";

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
