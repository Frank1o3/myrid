import assert from "node:assert/strict";
import test from "node:test";

import { renderComponent } from "../src/component.js";
import { createOwner } from "../src/owner.js";

class FakeNode {
    parentNode = null;
    childNodes = [];

    appendChild(child) {
        if (child instanceof FakeFragment) {
            for (const node of [...child.childNodes]) this.appendChild(node);
            return child;
        }
        child.parentNode?.removeChild(child);
        child.parentNode = this;
        this.childNodes.push(child);
        return child;
    }

    removeChild(child) {
        this.childNodes.splice(this.childNodes.indexOf(child), 1);
        child.parentNode = null;
        return child;
    }
}

class FakeFragment extends FakeNode { }

globalThis.Node = FakeNode;
globalThis.DocumentFragment = FakeFragment;

test("disposing an owner removes every root of a fragment component", () => {
    const host = new FakeNode();
    const owner = createOwner(() => {
        host.appendChild(
            renderComponent(() => {
                const fragment = new FakeFragment();
                fragment.appendChild(new FakeNode());
                fragment.appendChild(new FakeNode());
                return fragment;
            }),
        );
    });

    assert.equal(host.childNodes.length, 2);
    owner.dispose();
    assert.equal(host.childNodes.length, 0);
});
