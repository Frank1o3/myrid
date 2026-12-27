import { loadModuleWithStyles as __myridLoadModuleWithStyles0 } from "./runtime.b125555452217aea376ff7b33a18735405481f308d020c0595acd2468fb0a8e7.js";
import { createChildren as __myridCreateChildren, insert as __myridInsert, listen as __myridListen, mount as __myridMount, renderComponent as __myridRenderComponent } from "./runtime.b125555452217aea376ff7b33a18735405481f308d020c0595acd2468fb0a8e7.js";

import { onCleanup, signal } from "./runtime.b125555452217aea376ff7b33a18735405481f308d020c0595acd2468fb0a8e7.js";
import { createRouter, Link, RouterView } from "./router.925666854b05cf50ba403d26459d30740a5f54d0253bad1a3ed36ccbaafd15d6.js";
import Button from "./modules/src/components/Button.tsx.97b93a02e30b98e63571063d83e16e0f413e4257c6b8c6c4ec02464786c87723.js";
import { Card } from "./modules/src/components/Card.tsx.ef4793acfe8f2b81c2dd6d705a470fb205d3b45975cdd24cf0bbdc23b11a3c58.js";
import { CounterReadout } from "./modules/src/components/CounterReadout.tsx.a872a203eb389c3148e007c3f231df21e1417b3e1a5f6408b9c15f3e0f50794c.js";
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
			load: () => __myridLoadModuleWithStyles0(["/assets/styles/ffe088a51d2c724a2c155389e33a5a0ef91b588bb0f4bf35064d8b4db8402599.css"], () => import("./modules/src/pages/Dashboard.tsx.9acc1cdbb4ac5469c22f316b8f78f97c487a43a6168c4f0621f257ce76a663d4.js")).then((module) => module.Dashboard)
		},
		{
			path: "/lazy-failure",
			load: () => Promise.reject(new Error("lazy route load failed"))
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

import { scheduleModulePreloads as __myridScheduleModulePreloads } from "./runtime.b125555452217aea376ff7b33a18735405481f308d020c0595acd2468fb0a8e7.js";
__myridScheduleModulePreloads(["/assets/runtime/boundary.82e19800d0e7652634b277a2a4121489f0875a0f186d6863dd09ce1e2ed08c6f.js","/assets/runtime/children.fc44b682354f516208f8f252ae09cfd0f57a7e00d4ca5fdafcf85997651cc077.js","/assets/runtime/component.2dc26662c84a4d21905037cfa89a8575596b8c547d4edc60a43fddee0ba1815a.js","/assets/runtime/computed.3dff55bd7bdbf7f48286e8108b612602cc8097884cb97dce6f42c77a01165eb1.js","/assets/runtime/context.18f0e5b8d1da776cc18f62feed72577e43989eaf51cfbbf13f9b9d356ba09874.js","/assets/runtime/disposal.3f08042407ff845e33e2000426ff212dbc15c08f33fc82d942541336879482ed.js","/assets/runtime/dom.8bf7cf9a7481ece96b604fb6f60098ca1faa937ff422980591f310fd3b71294d.js","/assets/runtime/effect.ee00df3446dd32d26b6df0b513fa5298de7adbe6cc76c4b83ff29a2469d3dd2d.js","/assets/runtime/errors.de0f7e42b53e36aa5873fba600fed02cddf7316b2f922efd287690f8a43f648c.js","/assets/runtime/events.179236cb54f4cdeb6b88a78763529211f53376b405aa4de156326904f8281b40.js","/assets/runtime/insert.4aeb5316beeea176b8cbd13cbc42b0f5d51c6e99b9203589a2393daabec4b138.js","/assets/runtime/owner.93f973564412fe5afc2afbf42c10ea6357efbeb543d41982acc9d59e62c9a5b0.js","/assets/runtime/preload.7c4672d15eb7b1e3cc1d236754734b6984d815be2b663d5a6e6c34be6e3e8dca.js","/assets/runtime/props.0158ebf0954fc857a441b248695bbd0e409503eb66b18284c4ae0fc9d32a4460.js","/assets/runtime/provider.7c3fbeba93d60808b4defa9c0c4a223c0c254c387baf7871e74db0c110c39e6b.js","/assets/runtime/reactivity.5089803a825b38ecc208743db0ad4c729a9d722bd5e83160ab5a7ad5eb426253.js","/assets/runtime/render.a3485099407cdd1ee36e20ab9feff9b3666912e264c223fc5a1e3759014f4b2a.js","/assets/runtime/resource.58042b483f198489d5f430c2175502ff8557ccdd598c8b375010505b114bad66.js","/assets/runtime/scheduler.c5d971c1025bad8eddcd2264779d0998f1f8fefc920d99d41f16f584fcdeb3f9.js","/assets/runtime/signal.385187bf47a0f742aa93c47adff8eb2098c2c6b1800ad318523f54622a04b7ff.js","/assets/runtime/stylesheets.d3833af8cb3793efd48d227230c557e3a3218968a76c2e206bf28adfbc40148e.js","/assets/modules/src/pages/Dashboard.tsx.9acc1cdbb4ac5469c22f316b8f78f97c487a43a6168c4f0621f257ce76a663d4.js"],["/assets/styles/ffe088a51d2c724a2c155389e33a5a0ef91b588bb0f4bf35064d8b4db8402599.css"],"adaptive");
