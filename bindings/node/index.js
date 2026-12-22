import { createRequire } from "node:module";

const { Tracksy } = createRequire(import.meta.url)("./tracksy.node");

export { Tracksy };
