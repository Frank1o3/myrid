const target = document.querySelector("#app");
if (target === null) {
throw new Error("Myrid could not find the #app mount element.");
}
const element0 = document.createElement("main");
element0.setAttribute("class", "page");
const element1 = document.createElement("h1");
const text2 = document.createTextNode("Hello from Myrid");
element1.appendChild(text2);
element0.appendChild(element1);
const element3 = document.createElement("p");
const text4 = document.createTextNode("This page was compiled from standard TSX.");
element3.appendChild(text4);
element0.appendChild(element3);
const element5 = document.createElement("button");
element5.addEventListener("click", () => document.body.dataset.myridClicked = "yes");
const text6 = document.createTextNode("Click me");
element5.appendChild(text6);
element0.appendChild(element5);
const text7 = document.createTextNode(String(" "));
element0.appendChild(text7);
const element8 = document.createElement("small");
const text9 = document.createTextNode("Build year: ");
element8.appendChild(text9);
const text10 = document.createTextNode(String(new Date().getFullYear()));
element8.appendChild(text10);
element0.appendChild(element8);
target.replaceChildren(element0);
