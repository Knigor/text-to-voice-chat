# Text to Voice Chat

## Порядок атрибутов в шаблонах Vue

В компонентах приложения и на HTML-элементах располагай атрибуты в таком порядке.

1. Директивы и специальные атрибуты Vue — `v-for`, `v-if`, `:key`, `ref`, `v-slot`, `v-model` в порядке, заданном `vue/attributes-order`.
2. Динамические привязки через `:` или `v-bind:имя`, например `:aria-label`, `:title`, `:disabled` и `:class`.
3. Статические атрибуты и props, например `type`, `variant`, `size`, `class` и `required`.
4. Обработчики событий через `@` или `v-on`.

Группу определяй по синтаксису привязки. Внутри группы сохраняй смысловой порядок. Не меняй приоритет значений при использовании `v-bind="object"`.

```vue
<Button
    :aria-label="themeLabel"
    :title="themeLabel"
    type="button"
    variant="ghost"
    size="icon"
    @click="toggleTheme"
>
    <Moon aria-hidden="true" />
</Button>
```

Для проверки используй `bun run lint`. Базовые компоненты shadcn-vue в `src/components/ui` сохраняют исходный порядок атрибутов.
