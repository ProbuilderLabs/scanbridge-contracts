import { deployments } from "./generated/deployments.js";

export { deployments };
export type Network = keyof typeof deployments;
export type Deployment = (typeof deployments)[Network];

export { Client as RegistryClient } from "./generated/registry/index.js";
export { Client as CasesClient } from "./generated/cases/index.js";
