/* @jsxImportSource preact */
import { h } from "preact";

export function App({ items }: { items: string[] }) {
  return (
    <ul>
      {/* The list must stay ordered. */}
      <li>first</li>
      {/* one */}
      {/* two */}
      {/* three */}
      {items.map((item) => (
        // keys must be stable
        <li key={item}>{item /* label */}</li>
      ))}
      <li title="// not a comment">{"/* nor this */"}</li>
      {
        // a line comment in braces
      }
    </ul>
  );
}
