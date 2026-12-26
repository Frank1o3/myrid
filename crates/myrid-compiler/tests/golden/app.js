import { createChildren as __myridCreateChildren, insert as __myridInsert, listen as __myridListen, mount as __myridMount, renderComponent as __myridRenderComponent } from "./runtime.1bafa672fe0986b7664addae0d58e643ed2e1f3389ee01400a5e968fe49907fd.js";

import { onCleanup, signal } from "./runtime.1bafa672fe0986b7664addae0d58e643ed2e1f3389ee01400a5e968fe49907fd.js";
import { createRouter, Link, RouterView } from "./router.10ed095fa392b0ea7cabc2f5100a09c84e935b3da3af85e6baa171ed3c77b5ee.js";
import Button from "./modules/src/components/Button.tsx.a93007123a5dd85c1fa1291c3918b8ed38f492d6e71ced2c55b7e3d0d9a37fb7.js";
import { Card } from "./modules/src/components/Card.tsx.2eb37f7b789ec83e7fd4ed9e4a9b54914c946940ea5b43231978d0dbd4f25b8a.js";
import { CounterReadout } from "./modules/src/components/CounterReadout.tsx.0799aa58b2d21df7777c077a140fbe43394982373d235d857e2fac41862b9ec5.js";
const __myridDocument = document;
let routeCleanupCount = 0;
let lastRouterError = "";
function HomePage(count) {
	return __myridRenderComponent(Card, {
		title: "Counter",
		children: __myridCreateChildren((__myrid_parent0) => {
			const __myrid_component1 = __myridRenderComponent(CounterReadout, {
				id: "count",
				label: "Count",
				count
			});
			__myrid_parent0.appendChild(__myrid_component1);
			const __myrid_component2 = __myridRenderComponent(Button, {
				id: "increment",
				label: "Increment",
				onClick: (() => count.update((value) => value + 1))
			});
			__myrid_parent0.appendChild(__myrid_component2);
		})
	});
}
function UserPage(route) {
	const localCount = signal(0);
	onCleanup(() => {
		routeCleanupCount += 1;
	});
	return (() => {
		const __myrid_element3 = __myridDocument.createElement("section");
		__myrid_element3.setAttribute("class", "user-page");
		const __myrid_element4 = __myridDocument.createElement("h2");
		const __myrid_text5 = __myridDocument.createTextNode("User ");
		__myrid_element4.appendChild(__myrid_text5);
		__myridInsert(__myrid_element4, () => route.params.id);
		__myrid_element3.appendChild(__myrid_element4);
		const __myrid_element6 = __myridDocument.createElement("p");
		__myrid_element6.setAttribute("id", "route-query");
		const __myrid_text7 = __myridDocument.createTextNode("Tab: ");
		__myrid_element6.appendChild(__myrid_text7);
		__myridInsert(__myrid_element6, () => route.query.get("tab"));
		__myrid_element3.appendChild(__myrid_element6);
		const __myrid_element8 = __myridDocument.createElement("p");
		__myrid_element8.setAttribute("id", "route-hash");
		const __myrid_text9 = __myridDocument.createTextNode("Hash: ");
		__myrid_element8.appendChild(__myrid_text9);
		__myridInsert(__myrid_element8, () => route.hash);
		__myrid_element3.appendChild(__myrid_element8);
		const __myrid_element10 = __myridDocument.createElement("p");
		__myrid_element10.setAttribute("id", "route-local-count");
		__myridInsert(__myrid_element10, () => localCount.get());
		__myrid_element3.appendChild(__myrid_element10);
		const __myrid_element11 = __myridDocument.createElement("button");
		__myrid_element11.setAttribute("id", "route-increment");
		__myridListen(__myrid_element11, "click", () => localCount.update((value) => value + 1));
		const __myrid_text12 = __myridDocument.createTextNode("\n        Increment route state\n      ");
		__myrid_element11.appendChild(__myrid_text12);
		__myrid_element3.appendChild(__myrid_element11);
		return __myrid_element3;
	})();
}
function MissingPage(route) {
	return (() => {
		const __myrid_element13 = __myridDocument.createElement("p");
		__myrid_element13.setAttribute("id", "route-not-found");
		__myrid_element13.setAttribute("role", "status");
		const __myrid_text14 = __myridDocument.createTextNode("No Myrid route for ");
		__myrid_element13.appendChild(__myrid_text14);
		__myridInsert(__myrid_element13, () => route.path);
		return __myrid_element13;
	})();
}
function BrokenPage() {
	onCleanup(() => {
		routeCleanupCount += 1;
	});
	throw new Error("example route render failed");
}
function ConnectedNodePage() {
	return document.body;
}
export let router;
export function getRouteCleanupCount() {
	return routeCleanupCount;
}
export function getRouterError() {
	return lastRouterError;
}
export function App() {
	const count = signal(0);
	const appRouter = createRouter([
		{
			path: "/",
			component: () => HomePage(count)
		},
		{
			path: "/users/:id",
			component: UserPage
		},
		{
			path: "/broken",
			component: BrokenPage
		},
		{
			path: "/connected-node",
			component: ConnectedNodePage
		}
	], {
		notFound: MissingPage,
		onError(error) {
			lastRouterError = String(error);
		}
	});
	router = appRouter;
	return (() => {
		const __myrid_element15 = __myridDocument.createElement("main");
		__myrid_element15.setAttribute("class", "page");
		const __myrid_element16 = __myridDocument.createElement("h1");
		const __myrid_text17 = __myridDocument.createTextNode("Hello from Myrid");
		__myrid_element16.appendChild(__myrid_text17);
		__myrid_element15.appendChild(__myrid_element16);
		const __myrid_element18 = __myridDocument.createElement("nav");
		__myrid_element18.setAttribute("aria-label", "Example routes");
		const __myrid_component19 = __myridRenderComponent(Link, {
			id: "route-home-link",
			router: appRouter,
			to: "/",
			children: __myridCreateChildren((__myrid_parent20) => {
				const __myrid_text21 = __myridDocument.createTextNode("Home");
				__myrid_parent20.appendChild(__myrid_text21);
			})
		});
		__myrid_element18.appendChild(__myrid_component19);
		const __myrid_component22 = __myridRenderComponent(Link, {
			id: "route-user-link",
			router: appRouter,
			to: "/users/42?tab=profile#bio",
			children: __myridCreateChildren((__myrid_parent23) => {
				const __myrid_text24 = __myridDocument.createTextNode("User 42");
				__myrid_parent23.appendChild(__myrid_text24);
			})
		});
		__myrid_element18.appendChild(__myrid_component22);
		const __myrid_component25 = __myridRenderComponent(Link, {
			id: "route-missing-link",
			router: appRouter,
			to: "/does-not-exist",
			children: __myridCreateChildren((__myrid_parent26) => {
				const __myrid_text27 = __myridDocument.createTextNode("Unknown route");
				__myrid_parent26.appendChild(__myrid_text27);
			})
		});
		__myrid_element18.appendChild(__myrid_component25);
		__myrid_element15.appendChild(__myrid_element18);
		const __myrid_component28 = __myridRenderComponent(RouterView, {
			id: "route-view",
			router: appRouter
		});
		__myrid_element15.appendChild(__myrid_component28);
		return __myrid_element15;
	})();
}
function __myridMountApp(__myridTarget) {
return __myridMount(App, __myridTarget);
}
export { __myridMountApp as mountApp };
export default __myridMountApp();
