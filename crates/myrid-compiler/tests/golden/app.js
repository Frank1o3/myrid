import { signal } from "./runtime.e54efa2f3516c0032b03aea7117377e496185a73443b772e526ce7b67799f807.js";
import { createOwner as __myridCreateOwner } from "./runtime.e54efa2f3516c0032b03aea7117377e496185a73443b772e526ce7b67799f807.js";
import { effect as __myridEffect } from "./runtime.e54efa2f3516c0032b03aea7117377e496185a73443b772e526ce7b67799f807.js";
const __myridDocument = document;
const __myridError = Error;
const __myridMountedTargets = new WeakMap();
const __myridString = String;
function __myridMountApp(__myridTarget = __myridDocument.querySelector("#app")) {
if (__myridTarget === null) {
throw new __myridError("Myrid could not find the #app mount element.");
}
const __myridPrevious = __myridMountedTargets.get(__myridTarget);
if (__myridPrevious !== undefined) __myridPrevious.dispose();
let __myridRoot;
const __myridOwner = __myridCreateOwner((__myridScope) => {
const count = signal(0);
const element0 = __myridDocument.createElement("main");
element0.setAttribute("class", "page");
const element1 = __myridDocument.createElement("h1");
const text2 = __myridDocument.createTextNode("Hello from Myrid");
element1.appendChild(text2);
element0.appendChild(element1);
const element3 = __myridDocument.createElement("p");
element3.setAttribute("id", "count");
const text4 = __myridDocument.createTextNode("Count: ");
element3.appendChild(text4);
const text5 = __myridDocument.createTextNode("");
element3.appendChild(text5);
__myridEffect(() => { text5.data = __myridString((count.get())); });
element0.appendChild(element3);
const element6 = __myridDocument.createElement("button");
element6.setAttribute("id", "increment");
__myridScope.listen(element6, "click", () => count.update((value) => value + 1));
const text7 = __myridDocument.createTextNode("\n        Increment\n      ");
element6.appendChild(text7);
element0.appendChild(element6);
__myridRoot = element0;
__myridTarget.replaceChildren(__myridRoot);
__myridScope.onCleanup(() => __myridRoot.remove());
});
let __myridDisposed = false;
const __myridApplication = Object.freeze({
dispose() {
if (__myridDisposed) return;
__myridDisposed = true;
try { __myridOwner.dispose(); } finally {
if (__myridMountedTargets.get(__myridTarget) === __myridApplication) {
__myridMountedTargets.delete(__myridTarget);
}
}
}
});
__myridMountedTargets.set(__myridTarget, __myridApplication);
return __myridApplication;
}
export { __myridMountApp as mountApp };
export default __myridMountApp();
