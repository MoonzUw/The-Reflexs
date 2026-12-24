# The Reflexs

Mod nativo para [Horizon](https://github.com/horizon-rust/horizon) (Minecraft 26.4.1 em Rust): três dimensões de espelho, oito criaturas, três chefes, dezesseis missões e três contratos repetíveis. Textos em português e inglês.

## Instalar

1. Instale o Nightly do Horizon pelo launcher e crie uma instância nele.
2. Com esta pasta extraída, rode:

   ```sh
   horizon-launcher native-build . --instance "Nome da Instância" --trust-native-code
   ```

   Sem terminal: copie `the_reflexs.hmod` para a pasta `horizon-native-mods/` da instância e use **Build** no launcher.
3. Se o mod aparecer desligado, acrescente `mod.the_reflexs:true` em `horizon-mods.txt`, ao lado de `options.txt`.

O `.hmod` pronto serve só para o build `ee172b7`. Num Nightly mais novo, use a pasta: `cargo horizon-mod update` move o pino e mostra o que mudou.

## Começo

Vidro e ferro viram Cacos de Espelho; os cacos e um graveto, um **Espelho de Mão**. Olhe para água e use o espelho. O **Diário dos Reflexos**, que você recebe ao entrar no mundo, guia o resto.

| Dimensão | O que há lá | Chefe |
| --- | --- | --- |
| **O Avesso** | Mundo simétrico: o reflexo nos lagos é uma paisagem real, invertida | **Narciso** quase não sente golpes de frente. Atraia-o até um dos quatro espelhos |
| **Estilhaço** | Placas de vitral flutuando no vazio | **Caleidoscópio**: três olhos, um só verdadeiro. Três acertos o derrubam |
| **O Fundo** | Nanquim sobre papel, com o vermelho como única cor | **O Reflexo** copia seus movimentos do outro lado da arena |

## Testar (operador)

- `/reflexs kit`: espelhos, armas, armadura e as três oferendas
- `/reflexs arena`: leva à arena mais próxima da dimensão atual
- `/reflexs casa`: volta ao mundo de origem
- `/reflexs reset`: apaga o progresso das missões

## Mexer no mod

| Quero mudar | Onde |
| --- | --- |
| Itens, blocos, receitas, saques, atributos | `tools/gen_data.py` |
| Textos das missões e mensagens | `tools/textos.json` |
| Texturas | `tools/gen_textures.py` (precisa de Pillow) |
| Modelos e animações | `tools/gen_models.py` |
| Missões | `src/quests.rs` |
| Chefes | `src/boss.rs` |
| Relevo | `src/terrain.rs` |

`assets/`, `data/` e `src/models_data.rs` são gerados: mude o script e rode-o de novo. `cargo test` roda os testes depois que qualquer comando `cargo horizon-mod` tiver baixado o SDK.
