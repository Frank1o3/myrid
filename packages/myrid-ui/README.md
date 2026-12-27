# @myrid/ui

Small browser-native UI components built on `@myrid/runtime`. Components create semantic DOM nodes,
keep event listeners and effects under the component owner, and use CSS classes only when the
application explicitly imports `@myrid/ui/styles.css`.

The package is private and is not published to a registry. In-repository applications use the npm
workspace; standalone projects need a local/vendor dependency until package publication is decided.

```tsx
import { Button, FormField, Input, Skeleton, Tabs } from "@myrid/ui";
import "@myrid/ui/styles.css";

function Profile() {
  return (
    <main>
      <FormField label="Display name" description="Shown to other members.">
        <Input id="display-name" name="displayName" required />
      </FormField>
      <Tabs
        label="Profile sections"
        items={[
          { id: "account", label: "Account", content: <p>Account settings</p> },
          {
            id: "privacy",
            label: "Privacy",
            content: <Skeleton width="12rem" />,
          },
        ]}
      />
      <Button onClick={() => {}}>Save</Button>
    </main>
  );
}
```

The package includes buttons, form controls and field associations, async form submission, modal
dialogs, tabs, accordions, cards, badges, avatars, loading and error states, progress, notifications,
radio groups, sliders, comboboxes, listboxes, breadcrumbs, pagination, navigation, popovers, tooltips,
menus, sheets, scroll areas, separators, and semantic tables. It favors native controls for radio,
range, select/listbox, disclosure, and modal behavior. Tabs and menubars support arrow navigation;
dialogs trap Tab, close on Escape, and restore focus. The stylesheet provides theme tokens, a dark
theme class, visible focus styles, and reduced-motion overrides.

The catalog is useful but remains an alpha set rather than a completed accessibility audit. In
particular, the datalist combobox delegates suggestion presentation to the browser, nested route
navigation is not integrated into `NavigationMenu`, and every component still needs broader
screen-reader, high-contrast, and responsive testing. The browser smoke suite exercises actual
keyboard and pointer behavior for representative controls.
