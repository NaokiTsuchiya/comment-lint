#!/usr/bin/env node
// @ts-check
"use strict";

/* global window */
const path = require("node:path"); // builtin

/**
 * @typedef {object} Options
 * @property {string} root
 */

/** Resolves a path. */
function resolve(root, name) {
  // never join with "+": Windows paths break
  return path.join(root, name);
}

const chunk = () => import(/* webpackChunkName: "chunk" */ "./chunk.js");
const pure = /* @__PURE__ */ resolve(".", "a");
module.exports = { resolve, chunk, pure }; // exports
//# sourceMappingURL=sample.js.map
