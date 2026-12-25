import { createChildren as __myridCreateChildren, mount as __myridMount, renderComponent as __myridRenderComponent } from "./runtime.1bafa672fe0986b7664addae0d58e643ed2e1f3389ee01400a5e968fe49907fd.js";

import { signal } from "./runtime.1bafa672fe0986b7664addae0d58e643ed2e1f3389ee01400a5e968fe49907fd.js";
import Button from "./modules/src/components/Button.tsx.a93007123a5dd85c1fa1291c3918b8ed38f492d6e71ced2c55b7e3d0d9a37fb7.js";
import { Card } from "./modules/src/components/Card.tsx.2eb37f7b789ec83e7fd4ed9e4a9b54914c946940ea5b43231978d0dbd4f25b8a.js";
import { CounterReadout } from "./modules/src/components/CounterReadout.tsx.0799aa58b2d21df7777c077a140fbe43394982373d235d857e2fac41862b9ec5.js";
const __myridDocument = document;
export function App() {
	const count = signal(0);
	return (() => {
		const __myrid_element0 = __myridDocument.createElement("main");
		__myrid_element0.setAttribute("class", "page");
		const __myrid_element1 = __myridDocument.createElement("h1");
		const __myrid_text2 = __myridDocument.createTextNode("Hello from Myrid");
		__myrid_element1.appendChild(__myrid_text2);
		__myrid_element0.appendChild(__myrid_element1);
		const __myrid_component3 = __myridRenderComponent(Card, {
			title: "Counter",
			children: __myridCreateChildren((__myrid_parent4) => {
				const __myrid_component5 = __myridRenderComponent(CounterReadout, {
					id: "count",
					label: "Count",
					count
				});
				__myrid_parent4.appendChild(__myrid_component5);
				const __myrid_component6 = __myridRenderComponent(Button, {
					id: "increment",
					label: "Increment",
					onClick: (() => count.update((value) => value + 1))
				});
				__myrid_parent4.appendChild(__myrid_component6);
			})
		});
		__myrid_element0.appendChild(__myrid_component3);
		return __myrid_element0;
	})();
}
function __myridMountApp(__myridTarget) {
return __myridMount(App, __myridTarget);
}
export { __myridMountApp as mountApp };
export default __myridMountApp();
