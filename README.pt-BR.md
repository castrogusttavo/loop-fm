<h1 align="center">loop-fm</h1>

<p align="center">
  Uma rádio para o seu terminal em que toda música é código.<br>
  Todo mundo ouve o mesmo instante, e cada linha acende na hora em que toca.
</p>

<p align="center"><a href="README.md">English</a></p>

<p align="center"><img src="docs/demo.gif" alt="loop-fm tocando uma música: as linhas de código acendem a cada nota" width="760"></p>

## Instalar

Linux e macOS:

```sh
curl -fsSL https://raw.githubusercontent.com/castrogusttavo/loop-fm/main/install.sh | sh
```

Depois é só rodar `loop-fm`. Para ouvir, você não precisa do Sonic Pi.

O script confere o SHA-256 do download e coloca um único binário em `~/.local/bin`.
Se você tem Rust, também dá para compilar: `cargo install --locked --git https://github.com/castrogusttavo/loop-fm`
(no Linux, precisa dos cabeçalhos do ALSA: `alsa-lib` no Arch, `libasound2-dev` no Debian e no Ubuntu).

## Teclas

| Tecla | O que faz |
| --- | --- |
| `espaço` | Para, ou volta ao vivo |
| `n` `p` | Próxima música ou anterior, fora do ao vivo até você apertar `espaço` |
| `m` | Mudo |
| `↑` `↓` | Volume |
| `q` | Sai |

## Coloque sua música no ar

As músicas são escritas em [Sonic Pi](https://sonic-pi.net) e ficam em [`songs/`](songs). Crie um arquivo e abra um pull request:

```ruby
# title: Minha Música
# artist: seu-usuario-do-github
# style: lofi
# length: 90

live_loop :baixo do
  play :e2, release: 0.3
  sleep 0.5
end
```

Quando o PR é aceito, ela entra no ar sozinha. As regras e como ouvir antes estão no [CONTRIBUTING.md](CONTRIBUTING.md) (em inglês; pode abrir o PR em português).

## Como funciona

- **Não existe servidor de streaming.** A programação roda em círculo e o relógio diz em que ponto ela está.
  Duas pessoas que abrem a rádio às 15h02 calculam a mesma música no mesmo segundo. Se o seu relógio está errado, a sua rádio também está.
- **Cada música é gerada uma vez.** O GitHub Actions toca o código no Sonic Pi, sem janela e sem placa de som,
  e anota qual linha tocou cada nota. É isso que acende na sua tela.
- **As músicas ficam em `~/.cache/loop-fm`**, então cada uma é baixada uma vez só.

## Tenha a sua estação

```sh
studio/render.sh              # precisa de Docker e jq, gera songs/ em dist/
loop-fm --station dist        # uma pasta ou qualquer URL que sirva esses arquivos
```

Gerar leva o tempo que a música dura.

## Licença

[MIT](LICENSE) para o código e para as músicas deste repositório. Sem vínculo com o Sonic Pi.
