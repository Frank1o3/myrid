import { signal } from "@myrid/runtime";
import { AlertDialog, Button, FormField, Input, RadioGroup } from "@myrid/ui";

export function AccessibleUiPage() {
  const plan = signal("standard");
  const open = signal(false);
  return (
    <section aria-labelledby="accessible-title">
      <h2 id="accessible-title">Accessible controls</h2>
      <RadioGroup
        name="plan"
        label="Choose a plan"
        value={() => plan.get()}
        options={[
          { value: "standard", label: "Standard" },
          { value: "team", label: "Team" },
        ]}
        onChange={(value) => plan.set(value)}
      />
      <FormField label="Email" description="We will send the receipt here.">
        <Input id="receipt-email" type="email" required />
      </FormField>
      <Button onClick={() => open.set(true)}>Review selection</Button>
      <AlertDialog
        open={() => open.get()}
        title="Confirm plan"
        onOpenChange={(next) => open.set(next)}
        onClose={() => open.set(false)}
      >
        <p>Selected plan: {plan.get()}</p>
      </AlertDialog>
    </section>
  );
}
