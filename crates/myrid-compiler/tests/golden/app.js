import { loadModuleWithStyles as __myridLoadModuleWithStyles0 } from "./runtime.a747040442cf5dc622ebbc7a5cc2613aa82c0f5e6865f329f98ac99c5d0d8635.js";
import { createChildren as __myridCreateChildren, effect as __myridEffect, insert as __myridInsert, listen as __myridListen, mount as __myridMount, renderComponent as __myridRenderComponent, setProp as __myridSetProp, applyProps as __myridApplyProps } from "./runtime.a747040442cf5dc622ebbc7a5cc2613aa82c0f5e6865f329f98ac99c5d0d8635.js";

import { onCleanup, signal } from "./runtime.a747040442cf5dc622ebbc7a5cc2613aa82c0f5e6865f329f98ac99c5d0d8635.js";
import { createRouter, Link, RouterView } from "./router.25f2ea2220644bb72bdd94b292f80c8ca3c2cbcbf865d8ea096481522b8938ed.js";
import Button from "./modules/src/components/Button.tsx.fc010fb4773b3eebb68e4d4ca0c175c5c48ef1ae2fc78f885565ad595b8a7e44.js";
import { Card } from "./modules/src/components/Card.tsx.1009afd31e89e9aa821ec8f819679b0572c6d9e177ddd8c72c76e5fc01754068.js";
import { CounterReadout } from "./modules/src/components/CounterReadout.tsx.05eee02db35dbb6e918fe1fac7012a9e58d143257330f3abe59fb0b5e7f7e9b8.js";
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
			load: () => __myridLoadModuleWithStyles0(["/assets/styles/ffe088a51d2c724a2c155389e33a5a0ef91b588bb0f4bf35064d8b4db8402599.css"], () => import("./modules/src/pages/Dashboard.tsx.541045193ff6a24d8de706b0be3908bd9d8abfb3a882196b3a9d72099701f0dd.js")).then((module) => module.Dashboard)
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

import { scheduleModulePreloads as __myridScheduleModulePreloads } from "./runtime.a747040442cf5dc622ebbc7a5cc2613aa82c0f5e6865f329f98ac99c5d0d8635.js";
__myridScheduleModulePreloads(["/assets/runtime/async-view.93086c8c0c4fb4b40b67537f46b3c90e73d8995154ae7f030a7637831bcce6ed.js","/assets/runtime/boundary.298d44eca62090289df2b9f9e73cbafacffd1b7ea1d9dffc4d105740a1c15e88.js","/assets/runtime/children.fc44b682354f516208f8f252ae09cfd0f57a7e00d4ca5fdafcf85997651cc077.js","/assets/runtime/component.b7a8dfc2edfeedf33eb07a0ffb2f5ff8a100f207e5c094f8f41a2d741c45a09b.js","/assets/runtime/computed.763405419b405c309bdd4b1a7497e57f497a5500b674bebcaf97fa9ec2f48cb5.js","/assets/runtime/context.c5eba4d30e2a7c3061cd4599ff5e3036b7d7cffad2dc8572414b6d0007187036.js","/assets/runtime/disposal.c239d6b55890ea92b33d1146b7ad1ca3a55e0916ad864e4fae6060974b4cb0eb.js","/assets/runtime/dom.8bf7cf9a7481ece96b604fb6f60098ca1faa937ff422980591f310fd3b71294d.js","/assets/runtime/effect.5fce9332b620c833836c57927744aa7ad1a719baea953685fa2d2ae698b37781.js","/assets/runtime/errors.de0f7e42b53e36aa5873fba600fed02cddf7316b2f922efd287690f8a43f648c.js","/assets/runtime/events.3ced58aed0b1823c716f5fb2d0fb08fd75c3f617793d82592922e4639c53e71a.js","/assets/runtime/insert.50a469ba795d19f5503786eab9ce84242e6f2d4aa115ba10add1abdc2713619a.js","/assets/runtime/owner.b61da3f19b549bd2c398eda88c52ff15ffcd18b2cca537d3788eeb435a3740fd.js","/assets/runtime/preload.7c4672d15eb7b1e3cc1d236754734b6984d815be2b663d5a6e6c34be6e3e8dca.js","/assets/runtime/props.4e4709dfd88c2515152ba194f465eb233e3ee040e473f7eba703137d0bb3e9a9.js","/assets/runtime/provider.680bfb881201f9ae06561d60c034b125efc0280af4167f18ea3e028ab3b8cc89.js","/assets/runtime/reactivity.8e64e7a99f605f3945be54aa416b8eee8f96a12518be7825037864e0ceab8cdc.js","/assets/runtime/render.f02052490cb871b554063d98e44f0f92189c1f6f82108d033e30d66d808acf25.js","/assets/runtime/resource.149423da7518551a519d8f653122a6a0b4f518db6b10b33e749199810047deb3.js","/assets/runtime/scheduler.c5d971c1025bad8eddcd2264779d0998f1f8fefc920d99d41f16f584fcdeb3f9.js","/assets/runtime/signal.c20137a66c5d7fd97de1edd1a6471bf6b8f3e8f1fb107a06d2f157cae6cc01cf.js","/assets/runtime/stylesheets.d3833af8cb3793efd48d227230c557e3a3218968a76c2e206bf28adfbc40148e.js","/assets/modules/src/pages/Dashboard.tsx.541045193ff6a24d8de706b0be3908bd9d8abfb3a882196b3a9d72099701f0dd.js"],["/assets/styles/ffe088a51d2c724a2c155389e33a5a0ef91b588bb0f4bf35064d8b4db8402599.css"],"adaptive");
