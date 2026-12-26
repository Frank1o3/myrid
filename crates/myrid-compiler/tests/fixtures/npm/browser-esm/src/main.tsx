import { value } from '@scope/core';
import { format } from '@scope/core/format';
import { imported } from '@scope/core/import';

export const load = () => import('@scope/core/lazy');

function App() {
  return <main className="core" id="package-result">{format(value)}</main>;
}
