# Cuando lo que anotas es código

Esta es una página de la guía.
Sirve para lo que mejor hacen las páginas: guardar el arreglo que encontraste a las once de la noche.
Dentro de seis meses no lo vas a recordar.

Un bloque de código toma los colores de su lenguaje.
Con `title=` le pones el nombre del archivo.
Para crear uno, escribe `/` y elige **Bloque de código**.

```rust title="src/walk.rs"
fn time_to_take_her_out(hour: u8, been_out: bool) -> bool {
    match (hour, been_out) {
        (7..=9, false) => true,
        (20..=22, false) => true,
        _ => false,
    }
}
```

Eso es Rust, el lenguaje en el que está hecho Tisty.
Aquí va lo mismo contado como un flujo. A veces se entiende más rápido:

```mermaid
flowchart TD
  A[Rina te mira fijo] --> B{¿Ya salió hoy?}
  B -- No --> C[Sacarla]
  B -- Sí --> D{¿Te sigue mirando?}
  D -- Sí --> C
  D -- No --> E[Era hambre]
  C --> F[Vuelve con barro]
  F --> A
```

Los ajustes de un programa, en JSON, con sus colores:

```json title="settings.json"
{
  "language": "es",
  "walks": ["08:00", "21:00"],
  "remind": true,
  "vet": { "name": "South Clinic", "phone": "+56 9 1234 5678" }
}
```

Una consulta que escribiste una vez y funcionó:

```sql title="spending.sql"
SELECT month, SUM(amount) AS total
FROM spending
WHERE category = 'vet'
GROUP BY month
ORDER BY total DESC;
```

El comando que nunca recuerdas:

```bash title="fotos.sh"
rsync -a ~/Fotos/Rina/ /Volumes/Respaldo/Rina/
```

Y lo que cambió entre lo que funcionaba y lo que no:

```diff
- const WALKS: u8 = 1;
+ const WALKS: u8 = 2;
```

> [!TIP]
> El nombre del archivo se ve en la cabecera del bloque, y también en el PDF. Si imprimes esta página, los colores van con ella.

Cuando el código va dentro de una frase, va entre acentos graves: `cargo build --release`, `Ctrl` + `C`, `~/Fotos/Rina`.
Eso es código en línea. No lleva colores porque no los necesita.

Un último consejo, que vale más que el código: escribe debajo **por qué** era así.
El bloque te dice qué hiciste.
La línea de después te dice por qué, y eso es lo que de verdad se olvida.
