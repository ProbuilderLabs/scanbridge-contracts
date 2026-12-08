# Bindings

Generated TypeScript clients for the deployed contracts live here once the
first testnet deployment exists. They are produced with:

```bash
stellar contract bindings typescript --network testnet \
  --contract-id <id> --output-dir bindings/<contract> --overwrite
```

They will be published together with `deployments/testnet.json` as the npm
package `@probuilderlabs/scanbridge-contracts`, which the backend and frontend
repos depend on. Do not edit generated files by hand.
