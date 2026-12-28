import { loadModuleWithStyles as __myridLoadModuleWithStyles0 } from "./runtime.a4c382cbf3f9b5555d9644aadbfc4771ec75ae1f762a7e72bc0f0e1ff8b964c8.js";
import { createChildren as __myridCreateChildren, effect as __myridEffect, insert as __myridInsert, listen as __myridListen, mount as __myridMount, renderComponent as __myridRenderComponent, setProp as __myridSetProp, applyProps as __myridApplyProps } from "./runtime.a4c382cbf3f9b5555d9644aadbfc4771ec75ae1f762a7e72bc0f0e1ff8b964c8.js";

import { onCleanup, signal } from "./runtime.a4c382cbf3f9b5555d9644aadbfc4771ec75ae1f762a7e72bc0f0e1ff8b964c8.js";
import { createRouter, Link, RouterView } from "./router.937f032fb04f528dcec075cc6d64b639439541b145112cdced092fca49f2331d.js";
import Button from "./modules/src/components/Button.tsx.152e49ad6f3f0abf7428235dbbdc1e437591759f28599c48ea3b66f0715358e0.js";
import { Card } from "./modules/src/components/Card.tsx.aab114940a1fbd1b3da2dbb91f667b0a5537f41c2b4a6ca8cc819eefb8f267af.js";
import { CounterReadout } from "./modules/src/components/CounterReadout.tsx.1a4b81640c4d7e8f0c97a58bae72610f1a14cb9a09d67df20cd33bfc135fa23a.js";
const __myridDocument = document;
let routeCleanupCount = 0;
let lastRouterError = "";
function HomePage(count) {
	const iconProps = {
		viewBox: "0 0 16 16",
		"aria-label": "Myrid mark"
	};
	const customConfig = { label: "ready" };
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
			const __myrid_element3 = __myridDocument.createElementNS("http://www.w3.org/2000/svg", "svg");
			__myridApplyProps(__myrid_element3, () => ({
				id: "framework-svg",
				...iconProps
			}));
			const __myrid_element4 = __myridDocument.createElementNS("http://www.w3.org/2000/svg", "circle");
			__myridEffect(() => {
				__myridSetProp(__myrid_element4, "cx", 8);
			});
			__myridEffect(() => {
				__myridSetProp(__myrid_element4, "cy", 8);
			});
			__myridEffect(() => {
				__myridSetProp(__myrid_element4, "r", 6);
			});
			__myrid_element4.setAttribute("fill", "currentColor");
			__myrid_element3.appendChild(__myrid_element4);
			const __myrid_element5 = __myridDocument.createElementNS("http://www.w3.org/2000/svg", "foreignObject");
			__myridEffect(() => {
				__myridSetProp(__myrid_element5, "width", 4);
			});
			__myridEffect(() => {
				__myridSetProp(__myrid_element5, "height", 4);
			});
			const __myrid_element6 = __myridDocument.createElement("div");
			__myrid_element6.setAttribute("id", "svg-html-island");
			const __myrid_text7 = __myridDocument.createTextNode("HTML island");
			__myrid_element6.appendChild(__myrid_text7);
			__myrid_element5.appendChild(__myrid_element6);
			__myrid_element3.appendChild(__myrid_element5);
			__myrid_parent0.appendChild(__myrid_element3);
			const __myrid_element8 = __myridDocument.createElement("myrid-test-control");
			__myrid_element8.setAttribute("id", "custom-element");
			__myridEffect(() => {
				__myridSetProp(__myrid_element8, "config", customConfig);
			});
			__myrid_parent0.appendChild(__myrid_element8);
		})
	});
}
function UserPage(route) {
	const localCount = signal(0);
	onCleanup(() => {
		routeCleanupCount += 1;
	});
	return (() => {
		const __myrid_element9 = __myridDocument.createElement("section");
		__myrid_element9.setAttribute("class", "user-page");
		const __myrid_element10 = __myridDocument.createElement("h2");
		const __myrid_text11 = __myridDocument.createTextNode("User ");
		__myrid_element10.appendChild(__myrid_text11);
		__myridInsert(__myrid_element10, () => route.params.id);
		__myrid_element9.appendChild(__myrid_element10);
		const __myrid_element12 = __myridDocument.createElement("p");
		__myrid_element12.setAttribute("id", "route-query");
		const __myrid_text13 = __myridDocument.createTextNode("Tab: ");
		__myrid_element12.appendChild(__myrid_text13);
		__myridInsert(__myrid_element12, () => route.query.get("tab"));
		__myrid_element9.appendChild(__myrid_element12);
		const __myrid_element14 = __myridDocument.createElement("p");
		__myrid_element14.setAttribute("id", "route-hash");
		const __myrid_text15 = __myridDocument.createTextNode("Hash: ");
		__myrid_element14.appendChild(__myrid_text15);
		__myridInsert(__myrid_element14, () => route.hash);
		__myrid_element9.appendChild(__myrid_element14);
		const __myrid_element16 = __myridDocument.createElement("p");
		__myrid_element16.setAttribute("id", "route-local-count");
		__myridInsert(__myrid_element16, () => localCount.get());
		__myrid_element9.appendChild(__myrid_element16);
		const __myrid_element17 = __myridDocument.createElement("button");
		__myrid_element17.setAttribute("id", "route-increment");
		__myridListen(__myrid_element17, "click", () => localCount.update((value) => value + 1));
		const __myrid_text18 = __myridDocument.createTextNode("\n        Increment route state\n      ");
		__myrid_element17.appendChild(__myrid_text18);
		__myrid_element9.appendChild(__myrid_element17);
		return __myrid_element9;
	})();
}
function MissingPage(route) {
	return (() => {
		const __myrid_element19 = __myridDocument.createElement("p");
		__myrid_element19.setAttribute("id", "route-not-found");
		__myrid_element19.setAttribute("role", "status");
		const __myrid_text20 = __myridDocument.createTextNode("No Myrid route for ");
		__myrid_element19.appendChild(__myrid_text20);
		__myridInsert(__myrid_element19, () => route.path);
		return __myrid_element19;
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
			load: () => __myridLoadModuleWithStyles0(["/assets/styles/ffe088a51d2c724a2c155389e33a5a0ef91b588bb0f4bf35064d8b4db8402599.css"], () => import("./modules/src/pages/Dashboard.tsx.f7a9d48413036733357b6200ef29b05a63ca859a4f284af47b32da2d7c529656.js")).then((module) => module.Dashboard)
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
		const __myrid_element21 = __myridDocument.createElement("main");
		__myrid_element21.setAttribute("class", "page");
		const __myrid_element22 = __myridDocument.createElement("h1");
		const __myrid_text23 = __myridDocument.createTextNode("Hello from Myrid");
		__myrid_element22.appendChild(__myrid_text23);
		__myrid_element21.appendChild(__myrid_element22);
		const __myrid_element24 = __myridDocument.createElement("nav");
		__myrid_element24.setAttribute("aria-label", "Example routes");
		const __myrid_component25 = __myridRenderComponent(Link, {
			id: "route-home-link",
			router: appRouter,
			to: "/",
			children: __myridCreateChildren((__myrid_parent26) => {
				const __myrid_text27 = __myridDocument.createTextNode("Home");
				__myrid_parent26.appendChild(__myrid_text27);
			})
		});
		__myrid_element24.appendChild(__myrid_component25);
		const __myrid_component28 = __myridRenderComponent(Link, {
			id: "route-user-link",
			router: appRouter,
			to: "/users/42?tab=profile#bio",
			children: __myridCreateChildren((__myrid_parent29) => {
				const __myrid_text30 = __myridDocument.createTextNode("User 42");
				__myrid_parent29.appendChild(__myrid_text30);
			})
		});
		__myrid_element24.appendChild(__myrid_component28);
		const __myrid_component31 = __myridRenderComponent(Link, {
			id: "route-dashboard-link",
			router: appRouter,
			to: "/dashboard",
			children: __myridCreateChildren((__myrid_parent32) => {
				const __myrid_text33 = __myridDocument.createTextNode("Dashboard");
				__myrid_parent32.appendChild(__myrid_text33);
			})
		});
		__myrid_element24.appendChild(__myrid_component31);
		const __myrid_component34 = __myridRenderComponent(Link, {
			id: "route-missing-link",
			router: appRouter,
			to: "/does-not-exist",
			children: __myridCreateChildren((__myrid_parent35) => {
				const __myrid_text36 = __myridDocument.createTextNode("Unknown route");
				__myrid_parent35.appendChild(__myrid_text36);
			})
		});
		__myrid_element24.appendChild(__myrid_component34);
		__myrid_element21.appendChild(__myrid_element24);
		const __myrid_component37 = __myridRenderComponent(RouterView, {
			id: "route-view",
			router: appRouter
		});
		__myrid_element21.appendChild(__myrid_component37);
		return __myrid_element21;
	})();
}
function __myridMountApp(__myridTarget) {
return __myridMount(App, __myridTarget);
}
export { __myridMountApp as mountApp };
export default __myridMountApp();

import { scheduleModulePreloads as __myridScheduleModulePreloads } from "./runtime.a4c382cbf3f9b5555d9644aadbfc4771ec75ae1f762a7e72bc0f0e1ff8b964c8.js";
__myridScheduleModulePreloads(["/assets/runtime/children.fc44b682354f516208f8f252ae09cfd0f57a7e00d4ca5fdafcf85997651cc077.js","/assets/runtime/component.df9ef0856e855ab752c6250d1d4862f62c8ed0f0863e1aca984b435d223c1762.js","/assets/runtime/context.1aabbbd020d7216dec03052b792844c5b7293d6ea89c9c4a629d73e321f1ecfd.js","/assets/runtime/disposal.783dcec1843a265ca1d0b82fd1d2fc84f7e53070f67fc6d0fb04e0e906662fbe.js","/assets/runtime/dom.8bf7cf9a7481ece96b604fb6f60098ca1faa937ff422980591f310fd3b71294d.js","/assets/runtime/effect.b470aafecc279bcb3159e7cf30b4a37be80c832bc591b54093f36c2ae3b531fa.js","/assets/runtime/errors.de0f7e42b53e36aa5873fba600fed02cddf7316b2f922efd287690f8a43f648c.js","/assets/runtime/events.0a46b64e2f7abd39c6d40c6b51f465aa479c023377f2b5381291ef38f5b9b3ab.js","/assets/runtime/insert.b2511fc5ac33e95a39332ee37dabdfc6790ba846820a078880a029389470be22.js","/assets/runtime/owner.dd78eb07e7a7d3e4423be59f72eb610a8c7fe67c71b06574bb34a4f07e72043a.js","/assets/runtime/preload.7c4672d15eb7b1e3cc1d236754734b6984d815be2b663d5a6e6c34be6e3e8dca.js","/assets/runtime/props.33124e8d1e7e884e718122f06b2a4ec250a56b241c3b28ecd7da79875e1bc989.js","/assets/runtime/resource.24d50f59bf97c80f714673983da955c2c167d84c1205b8748726117eee10a4fd.js","/assets/runtime/scheduler.c5d971c1025bad8eddcd2264779d0998f1f8fefc920d99d41f16f584fcdeb3f9.js","/assets/runtime/signal.2c643dbedf136599a98a8c5336b3a1efa2256cc1c1e8c166d9faf62e6a1dca09.js","/assets/runtime/stylesheets.d3833af8cb3793efd48d227230c557e3a3218968a76c2e206bf28adfbc40148e.js","/assets/modules/src/pages/Dashboard.tsx.f7a9d48413036733357b6200ef29b05a63ca859a4f284af47b32da2d7c529656.js"],["/assets/styles/ffe088a51d2c724a2c155389e33a5a0ef91b588bb0f4bf35064d8b4db8402599.css"],"adaptive");
