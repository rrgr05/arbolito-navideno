# 🎄 Arbolito navideño

Un arbolito de Navidad animado para el escritorio de **Windows 10 y 11**, hecho en Rust.
Se queda sobre el escritorio como un adorno: sin marco, con fondo transparente y siempre visible.

<p align="center">
  <img src="docs/capturas/arbol-real.png" width="420" alt="Árbol de estilo Real con nieve acumulada">
</p>

## Capturas

| Real | Actual | Caricatura | Color propio |
|:---:|:---:|:---:|:---:|
| <img src="docs/capturas/arbol-real.png" width="200" alt="Estilo Real"> | <img src="docs/capturas/arbol-actual.png" width="200" alt="Estilo Actual"> | <img src="docs/capturas/arbol-caricatura.png" width="200" alt="Estilo Caricatura"> | <img src="docs/capturas/arbol-color-propio.png" width="200" alt="Árbol con color propio"> |

En el escritorio el fondo es transparente; en las capturas se ha puesto un cielo nocturno para que se aprecie el brillo.

### Opciones

<p align="center">
  <img src="docs/capturas/opciones-1.png" width="300" alt="Opciones: árbol y decorado">
  <img src="docs/capturas/opciones-2.png" width="300" alt="Opciones: nieve, luces y rendimiento">
</p>

## Descargar

Ve a **[Releases](../../releases/latest)** y descarga `ArbolitoNavideno-Setup-x.y.z.exe`.

> Windows SmartScreen puede avisar de que el instalador no está firmado: pulsa
> **Más información → Ejecutar de todas formas**.

## Cómo se usa

- **Arrastrar** con el ratón para moverlo.
- Los clics **atraviesan** las zonas vacías de alrededor del árbol: puedes pulsar lo que haya debajo.
- **Doble clic** para abrir las opciones.
- **Clic derecho** para el menú rápido (opciones, siempre encima, regalos, estilo, luces, cerrar).

## Opciones

| Sección | Qué se puede cambiar |
|---|---|
| **Árbol** | Estilo (Real, Actual, Caricatura), color (verde, blanco, negro o uno propio a elegir), tamaño, siempre encima |
| **Decorado** | Estrella, esferas (cantidad y color), moños, bastones, regalos, falda, nieve en las ramas, nieve cayendo (con acumulación opcional en ramas, regalos y suelo), piñas y bayas |
| **Guirnalda** | Espumillón, perlas o cinta · 6 colores · espiral a la derecha, a la izquierda o anillos · cantidad · giro |
| **Luces** | 14 efectos (fijas, parpadeo, secuencia, respirar, pulso, destellos, cascada, ciclo de color, espectro, onda arcoíris, aurora, degradado, transición…), color, velocidad y cantidad |
| **Rendimiento** | Fluidez: Ahorro (10 fps), Normal (20 fps), Fluido (30 fps) |

Cada estilo de árbol recuerda su propio decorado. La configuración se guarda sola.

## Consumo

Pensado para estar siempre abierto gastando lo mínimo:

- Prioridad baja y *modo eficiencia* de Windows 11.
- El árbol se pinta una sola vez como imagen; cada fotograma solo dibuja luces y animaciones.
- No repinta si está minimizado o si no hay nada animado.
- Devuelve a Windows la memoria que no usa (≈ 20 MB en el Administrador de tareas).
- Solo se puede abrir una vez.

## Compilar desde el código

Requisitos: [Rust](https://rustup.rs) (estable) y, para el instalador, [Inno Setup 6](https://jrsoftware.org/isinfo.php).

```powershell
cargo build --release                      # target\release\arbolito_navidad.exe
.\instalador\crear_instalador.ps1          # dist\ArbolitoNavideno-Setup-<versión>.exe
```

Para regenerar las capturas del README (no toca tu configuración):

```powershell
$env:ARBOLITO_CAPTURA="$PWD\docs\capturas"; .\target\release\arbolito_navidad.exe; Remove-Item Env:ARBOLITO_CAPTURA
```

Para publicar una versión nueva, sube `version` en `Cargo.toml` y vuelve a generar el instalador:
al instalarlo se actualiza la versión anterior en lugar de duplicarse.

## Licencia

[MIT](LICENSE)
