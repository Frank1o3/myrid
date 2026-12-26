import { createChildren as __myridCreateChildren, insert as __myridInsert, listen as __myridListen, mount as __myridMount, renderComponent as __myridRenderComponent } from "./runtime.0ba88cae253343fa5605dc1193d62de7d789cf42fc0417eccffed33631436539.js";

import { onCleanup, signal } from "./runtime.0ba88cae253343fa5605dc1193d62de7d789cf42fc0417eccffed33631436539.js";
import { createRouter, Link, RouterView } from "./router.d840ee8b08733b9c2a30ed8fb1a15c3cc636f88fd3c0fef15137266344025edc.js";
import Button from "./modules/src/components/Button.tsx.bf62326fb6d0f3ccc6c20f781ca085d29379882034535e9413c067ad78b72828.js";
import { Card } from "./modules/src/components/Card.tsx.73199c60689c20c08976edfadff0573a0eadc66ed3edbead83e949a7585c40fd.js";
import { CounterReadout } from "./modules/src/components/CounterReadout.tsx.073c92b5e74afb4fcd07726cd7b86be6af5dd03ca595896d745f8c0d5234861b.js";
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
		},
		{
			path: "/dashboard",
			load: () => import("./modules/src/pages/Dashboard.tsx.df8c0c79741c25fb9f5d8d6764115f0a9fc91cf4191a124132e977cafa7e007c.js").then((module) => module.Dashboard)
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
			id: "route-dashboard-link",
			router: appRouter,
			to: "/dashboard",
			children: __myridCreateChildren((__myrid_parent26) => {
				const __myrid_text27 = __myridDocument.createTextNode("Dashboard");
				__myrid_parent26.appendChild(__myrid_text27);
			})
		});
		__myrid_element18.appendChild(__myrid_component25);
		const __myrid_component28 = __myridRenderComponent(Link, {
			id: "route-missing-link",
			router: appRouter,
			to: "/does-not-exist",
			children: __myridCreateChildren((__myrid_parent29) => {
				const __myrid_text30 = __myridDocument.createTextNode("Unknown route");
				__myrid_parent29.appendChild(__myrid_text30);
			})
		});
		__myrid_element18.appendChild(__myrid_component28);
		__myrid_element15.appendChild(__myrid_element18);
		const __myrid_component31 = __myridRenderComponent(RouterView, {
			id: "route-view",
			router: appRouter
		});
		__myrid_element15.appendChild(__myrid_component31);
		return __myrid_element15;
	})();
}
function __myridMountApp(__myridTarget) {
return __myridMount(App, __myridTarget);
}
export { __myridMountApp as mountApp };
export default __myridMountApp();

import { scheduleModulePreloads as __myridScheduleModulePreloads } from "./runtime.0ba88cae253343fa5605dc1193d62de7d789cf42fc0417eccffed33631436539.js";
__myridScheduleModulePreloads(["/assets/runtime.0ba88cae253343fa5605dc1193d62de7d789cf42fc0417eccffed33631436539.js","/assets/modules/src/pages/Dashboard.tsx.df8c0c79741c25fb9f5d8d6764115f0a9fc91cf4191a124132e977cafa7e007c.js"],[],"adaptive");
