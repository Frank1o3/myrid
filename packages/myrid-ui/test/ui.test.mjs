import assert from "node:assert/strict";
import test from "node:test";

import * as ui from "../src/index.js";

test("UI entry exports the implemented accessible primitives", () => {
  for (const name of [
    "Button",
    "ButtonGroup",
    "IconButton",
    "AlertDialog",
    "Breadcrumbs",
    "Combobox",
    "ContextMenu",
    "DropdownMenu",
    "FormControl",
    "Input",
    "Listbox",
    "Menubar",
    "NavigationMenu",
    "Notification",
    "Pagination",
    "Popover",
    "RadioGroup",
    "ScrollArea",
    "Separator",
    "Sheet",
    "Slider",
    "Table",
    "Tooltip",
    "Textarea",
    "Select",
    "Checkbox",
    "Switch",
    "FormField",
    "Form",
    "Dialog",
    "Accordion",
    "Tabs",
    "Spinner",
    "Skeleton",
    "Progress",
    "LoadingOverlay",
    "EmptyState",
    "ErrorState",
    "Toast",
    "Card",
    "Badge",
    "Avatar",
  ]) {
    assert.equal(
      typeof ui[name],
      "function",
      `${name} must be exported from the package root`,
    );
  }
});
