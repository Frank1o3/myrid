import { createClient } from "@myrid/client";
import { Form } from "@myrid/ui";
import { FormField, Input } from "@myrid/ui";

export function HttpFormPage() {
  const client = createClient({ baseURL: "/api", defaults: { timeoutMs: 8_000 } });
  return (
    <section aria-labelledby="http-title">
      <h2 id="http-title">HTTP form</h2>
      <Form
        onSubmit={async (form) => {
          const data = new FormData(form);
          await client.post("/profile", { displayName: String(data.get("displayName")) });
        }}
      >
        <FormField label="Display name">
          <Input id="display-name" name="displayName" required />
        </FormField>
        <button type="submit">Save profile</button>
      </Form>
    </section>
  );
}
