import { render, screen, within } from "@testing-library/react";
import { Sazonalidade } from "./Sazonalidade";

const indices = Array.from({ length: 12 }, (_, i) => ({ mes: i + 1, indice: i === 0 ? 184.6 : 92.3, anos: 2 }));

test("mostra os 12 meses com o índice em texto e diz quantos anos entraram", () => {
  render(<Sazonalidade rotulo="Sazonalidade do SIA" indices={indices} />);
  const t = screen.getByRole("table");
  expect(within(t).getAllByRole("row")).toHaveLength(13);
  expect(within(screen.getByRole("row", { name: /janeiro/ })).getByText("184,6")).toBeInTheDocument();
  expect(screen.getByText(/Média de 2 anos completos/)).toBeInTheDocument();
});

test("sem 2 anos completos orienta o que fazer em vez de ficar vazio", () => {
  render(<Sazonalidade rotulo="Sazonalidade do SIH" indices={null} />);
  expect(screen.getByText(/Precisa de 2 anos completos/)).toBeInTheDocument();
  expect(screen.queryByRole("table")).toBeNull();
});
