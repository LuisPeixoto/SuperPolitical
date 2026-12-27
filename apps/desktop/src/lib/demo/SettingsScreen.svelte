<script lang="ts">
  import { palettePreviews, type PaletteName } from "../tokens.ts";
  import Board from "../shell/Board.svelte";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import PalettePreview from "../ui/PalettePreview.svelte";
  import Panel from "../ui/Panel.svelte";
  import Select from "../ui/Select.svelte";
  import Chips from "../ui/Chips.svelte";
  import Slider from "../ui/Slider.svelte";
  import Switch from "../ui/Switch.svelte";
  import Tag from "../ui/Tag.svelte";

  const pages = [
    "Todos",
    "Jogo e tempo",
    "Avisos",
    "Tela e mapa",
    "Leitura e acesso",
    "Som",
    "Atalhos",
    "Inteligência artificial",
    "Privacidade",
    "Fontes e créditos",
  ];
  let page = $state("Todos");
  const choices = $state<Record<string, string>>({});
  const options = (...names: string[]) => names.map((name) => ({ value: name, label: name }));
  const switches = $state<Record<string, boolean>>({
    "Partida sem volta": false,
    "Uma empresa grande quebrar": false,
    "Leitor de tela": false,
    "Reduzir movimento": false,
    "Enviar relatório de erros": false,
    "Estatísticas de uso": false,
  });
  const names: Record<PaletteName, string> = { standard: "Normais", safe: "Sem vermelho", contrast: "Alto contraste" };
</script>

{#snippet pick(label: string, names: string[])}<Select
    {label}
    options={options(...names)}
    value={choices[label] ?? names[0]!}
    onchange={(value) => (choices[label] = value)}
  />{/snippet}
{#snippet toggle(label: string, hint?: string)}<Switch
    {label}
    {hint}
    checked={switches[label] ?? true}
    onchange={(value) => (switches[label] = value)}
  />{/snippet}

<Panel edge="right" width={290} label="Ajustes">
  <CardTitle title="Ajustes" main />
  <div class="pages">
    {#each pages as name (name)}<button
        type="button"
        class="t-lead"
        aria-pressed={name === page}
        onclick={() => (page = name)}
      >
        {name}
      </button>{/each}
  </div>
  <p class="t-caption muted push">Versão 0.3.0, funciona sem internet</p>
</Panel>
<Board>
  <div class="grid">
    <Card>
      <CardTitle title="Jogo e tempo" />
      {@render pick("Dificuldade", ["Realista", "Suave", "Dura"])}
      <div class="row">
        <span class="t-row plain">Avançar por</span><Chips
          label="Avançar por"
          value={choices.step ?? "Dia"}
          onchange={(value) => (choices.step = value)}
          options={options("Dia", "Semana", "Mês", "Ano")}
        />
      </div>
      {@render pick("Velocidade padrão", ["Normal", "Rápida", "Máxima"])}
      {@render toggle("Ajuda para iniciantes")}{@render toggle(
        "Mostrar chances exatas",
        "Desligue para jogar às cegas",
      )}{@render toggle("Partida sem volta", "Um só arquivo, sem recarregar")}
    </Card>
    <Card>
      <CardTitle title="Parar o tempo quando" />
      {#each ["Houver eleição", "Uma crise começar", "Um ministro pedir demissão", "Uma votação terminar", "Um país romper relações", "Uma empresa grande quebrar"] as name (name)}{@render toggle(
          name,
        )}{/each}
      <div><Button>Criar aviso próprio</Button></div>
    </Card>
    <Card>
      <CardTitle title="Tela e mapa" />
      {@render pick("Resolução", ["1920 × 1080", "2560 × 1440"])}{@render pick("Mapa padrão", [
        "Político com relevo",
        "Satélite",
      ])}{@render pick("Detalhe do mapa", ["Alto", "Médio"])}
      {@render toggle("Limitar a 60 quadros")}{@render toggle("Animações")}{@render pick("Idioma", [
        "Português (Brasil)",
        "Inglês",
      ])}{@render toggle("Música", "Cada parte do jogo tem a sua")}
    </Card>
    <Card>
      <CardTitle title="Leitura e acesso" />
      <Slider label="Tamanho do texto" value={50} text="100%" />
      {@render pick("Cores do mapa", ["Normais", "Sem vermelho", "Alto contraste"])}
      <div class="palettes">
        {#each Object.keys(palettePreviews) as PaletteName[] as name (name)}<PalettePreview
            palette={name}
            label={names[name]}
          />{/each}
      </div>
      {@render toggle("Tudo pelo teclado")}{@render toggle("Leitor de tela")}{@render toggle("Reduzir movimento")}
    </Card>
    <Card>
      <CardTitle title="Inteligência artificial"><Tag text="Opcional" /></CardTitle>
      {@render pick("Quem escreve os textos", ["Modelos prontos", "Modelo no computador"])}
      <p class="t-row plain body">
        Também dá para usar um modelo no seu computador ou a sua própria chave. A IA só escreve: nunca muda números do
        mundo.
      </p>
      {@render toggle("Mostrar de onde vem cada número")}{@render toggle("Marcar textos feitos por IA")}
    </Card>
    <Card>
      <CardTitle title="Privacidade e créditos" />
      {@render toggle("Enviar relatório de erros", "Nada sai do computador sem você deixar")}{@render toggle(
        "Estatísticas de uso",
      )}
      <KeyValues
        height={36}
        rows={[
          { label: "Mapa e relevo", value: "Natural Earth, domínio público" },
          { label: "Cidades", value: "GeoNames, CC BY 4.0" },
          { label: "Indicadores", value: "Banco Mundial, CC BY 4.0" },
          { label: "Personagens e partidos", value: "fictícios" },
        ]}
      />
    </Card>
  </div>
  <footer>
    <span class="t-base muted">Os ajustes são salvos sozinhos.</span><Button>Voltar ao padrão</Button><Button href="#/">
      Sair para o menu
    </Button>
  </footer>
</Board>

<style>
  .pages {
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
  }

  .pages button {
    height: var(--control-large);
    border: 0;
    border-radius: var(--radius-tile);
    background: transparent;
    padding: 0 var(--space-14);
    text-align: left;
    font-weight: 400;
  }

  .pages button:hover,
  .pages button[aria-pressed="true"] {
    background: var(--raised);
  }

  .pages button[aria-pressed="true"] {
    font-weight: 600;
  }

  .push {
    margin-top: auto;
  }

  .plain {
    font-weight: 400;
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: var(--space-8);
    min-height: var(--control-large);
  }

  .grid {
    flex: 1 1 auto;
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(380px, 1fr));
    gap: var(--gap-cards);
  }

  .palettes {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--space-8);
  }

  footer {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-8);
  }

  footer span {
    margin-right: auto;
  }
</style>
