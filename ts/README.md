# Lumet TypeScript packages

Run `make generate-ts` to generate the TypeScript packages under `ts/gen`.

The generator emits package metadata for the LLB packages and a path mapping
file at `ts/gen/tsconfig.lumet.json`. A consuming project can extend that file
and use the requested import names:

```json
{
  "extends": "../lumet/ts/gen/tsconfig.lumet.json"
}
```

```ts
import { Image, Scratch } from "lumet:llb";
import { Default, New } from "lumet:imagemetaresolver";
import { NewImageMetaResolver } from "lumet:sourceresolver";
import { Build, WithFilename } from "lumet:llbbuild";
```

The generated TypeScript functions call the host-provided `__llb` runtime
binding. A V8/embedding host must install that binding before calling the
facade; the package generation does not replace the C ABI or host runtime.
