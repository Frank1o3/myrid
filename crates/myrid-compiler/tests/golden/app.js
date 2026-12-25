import { signal } from "./runtime.js";
import { effect as __myridEffect } from "./runtime.js";
const __myridDocument = document;
const __myridError = Error;
const __myridString = String;
function __myridApp() {
const count = signal(0);
const target0 = __myridDocument.querySelector("#app");
if (target0 === null) {
throw new __myridError("Myrid could not find the #app mount element.");
}
const element1 = __myridDocument.createElement("main");
element1.setAttribute("class", "page");
const element2 = __myridDocument.createElement("h1");
const text3 = __myridDocument.createTextNode("Hello from Myrid");
element2.appendChild(text3);
element1.appendChild(element2);
const element4 = __myridDocument.createElement("p");
element4.setAttribute("id", "count");
const text5 = __myridDocument.createTextNode("Count: ");
element4.appendChild(text5);
const text6 = __myridDocument.createTextNode("");
element4.appendChild(text6);
__myridEffect(() => { text6.data = __myridString((count.get())); });
element1.appendChild(element4);
const element7 = __myridDocument.createElement("button");
element7.setAttribute("id", "increment");
element7.addEventListener("click", () => count.update((value) => value + 1));
const text8 = __myridDocument.createTextNode("\n        Increment\n      ");
element7.appendChild(text8);
element1.appendChild(element7);
target0.replaceChildren(element1);
}
__myridApp();
