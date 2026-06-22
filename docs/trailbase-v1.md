# Install & Run | TrailBase

Welcome! In this *Getting Started* guide, we’ll first see how to install TrailBase, followed by tutorials on building our first small applications.

TrailBase is a **single executable** and therefore very easy to install. It’s as simple as downloading the latest [release](https://github.com/trailbaseio/trailbase/releases) for your system and running it. If you prefer building your own binary, check out our [GitHub](https://github.com/trailbaseio/trailbase) page.

If you want to get started even quicker, you can simply run one of the following commands:

-   [Linux/MacOS](https://trailbase.io/getting-started/install/#tab-panel-80)

-   [Windows](https://trailbase.io/getting-started/install/#tab-panel-81)
-   [Docker](https://trailbase.io/getting-started/install/#tab-panel-82)

```
curl -sSL https://trailbase.io/install.sh | bash
```

Once installed, you can run

```
trail help
```

to check that the executable is properly installed and list all available command line options.

If you want to install the auth UI, you can simply run:

```
trail components add trailbase/auth_ui
```

, which will add a WASM component exposing additional UI endpoints.

## Starting the Server & Admin Dashboard

[Section titled “Starting the Server & Admin Dashboard”](https://trailbase.io/getting-started/install/#starting-the-server--admin-dashboard)

After successfully installing TrailBase above, you can run

```
trail run
```

to bring up the server on `localhost:4000`.

On first start, a `./traildepot` folder will be created. It contains configuration, databases, secrets and a few more things. Moreover, an admin user will be created and their credentials printed to the terminal. Watch out for something like:

```
Created new admin user:        email: 'admin@localhost'        password: '<random>'
```

Optionally, you can change the credentials to something more fitting:

```
trail user change-password admin@localhost mypasswordtrail user change-email admin@localhost me@mydomain.org
```

Armed with your new credentials, open [http://localhost:4000/\_/admin/](http://localhost:4000/_/admin/) in your browser and log in.

We encourage you to take a few minutes, click around, and maybe create a table or two. Note that when creating, altering, or deleting tables, indexes or views a schema migration file will be created in `traildepot/migrations`. This allows TrailBase to enforce consistent schemas across multiple database instances for dev, test, prod, … .

If you installed the auth UI above, feel free to also explore [http://localhost:4000/\_/auth/login](http://localhost:4000/_/auth/login).

If you like what you see and want to get your hands dirty, consider checking out some of the tutorials. Lastly, if you have any issues or feedback, don’t hesitate and reach out either on [GitHub](https://github.com/trailbaseio/trailbase) or via *[contact@trailbase.io](mailto:contact@trailbase.io)*.

---
Source: [Install & Run](https://trailbase.io/getting-started/install/)

# TypeScript API, Vector Search & UI | TrailBase

This article is a short introduction to TrailBase and some of its features. We’ll bootstrap a database with coffee data, implement a custom TypeScript HTTP handler for finding the best matches using vector search, and deploy a simple production-ready web app all in ~100 lines of code.

![screenshot](https://trailbase.io/_astro/screenshot0.CaeMVfOa_ZHgYem.webp)

The conclusion of this tutorial is part of the main code repository and can be found [here](https://trailbase.io/getting-started/first-ui-app/examples/coffee-vector-search) or downloaded by running:

```
$ git clone https://github.com/trailbaseio/trailbase$ cd trailbase/examples/coffee-vector-search
```

Before building the app, let’s import some data. Keeping it simple, we’ll use the `sqlite3` CLI[1](https://trailbase.io/getting-started/first-ui-app/#user-content-fn-1) directly to import `examples/coffee-vector-search/arabica_data_cleaned.csv` with the following SQL script:

```
-- First create the strictly typed "coffee" table.CREATE TABLE coffee (  Species TEXT,  Owner TEXT,  Aroma REAL,  Flavor REAL,  Acidity REAL,  Sweetness REAL,  embedding BLOB) STRICT;-- Then import the data into a "temporary" table..mode csv.import arabica_data_cleaned.csv temporary-- Then import the un-typed temporary data into the typed "coffee" table.INSERT INTO coffee (Species, Owner, Aroma, Flavor, Acidity, Sweetness)  SELECT    Species,    Owner,    CAST(Aroma AS REAL) AS Aroma,    CAST(Flavor AS REAL) AS Flavor,    CAST(Acidity AS REAL) AS Acidity,    CAST(Sweetness AS REAL) AS Sweetness  FROM temporary;-- And clean up.DROP TABLE temporary;
```

Note that we didn’t initialize the vector `embedding`. This is merely because `sqlite3` doesn’t have the necessary extensions built-in. We’ll update the entries later on, adding the embedding as part of our initial database migrations[2](https://trailbase.io/getting-started/first-ui-app/#user-content-fn-2).

From within the `example/coffee-vector-search` directory, you can execute the script above and import the coffee data by running:

```
$ mkdir -p traildepot/data$ cat import.sql | sqlite3 traildepot/data/main.db -
```

After importing the data while still in the same directory, we can start the `trail` server:

```
$ trail run
```

Because `trail` starts for the first time the migrations in `traildepot/migrations` will be applied, which are essentially:

```
UPDATE coffee SET embedding = vec_f32(FORMAT("[%f, %f, %f, %f]", Aroma, Flavor, Acidity, Sweetness));
```

initializing the previously skipped `coffee.embedding` for all records.

We can use WASM components to declare custom HTTP API routes among other things. Any time you start `trail run`[3](https://trailbase.io/getting-started/first-ui-app/#user-content-fn-3), WebAssembly components, i.e. `.wasm` files, under `traildepot/wasm` will be loaded (compiled from WASM IR to native) and initialized. So let’s get started.

First we need to set up the project in which the code for our endpoints lives and which ultimately compiles into a `.wasm` component:

-   [TypeScript](https://trailbase.io/getting-started/first-ui-app/#tab-panel-76)

-   [Rust](https://trailbase.io/getting-started/first-ui-app/#tab-panel-77)

```
mkdir endpointcd endpoint# Init a node ESM project:npm init -ynpm pkg set type="module";# Install dependencies:npm install -D vite typescript ts-node eslint prettier @types/node @bytecodealliance/jconpm install trailbase-wasm# Init TypeScript:npx tsc --inittouch index.ts# Init Vite:echo "import { defineConfig } from 'vite'export default defineConfig({  build: {    lib: {      entry: './index.ts',      formats: ['es'],      fileName: 'index',    },    rollupOptions: {      preserveEntrySignatures: 'strict',      external: /(wasi|trailbase):.*/,    },  },})" > vite.config.ts# Build empty 'index.ts' to check everything works:npx vite build
```

With the project set up, we can define the actual endpoint to find our desired coffee. Alternatively, you can peek in `examples/coffee-vector-search/guests` to see the result.

-   [TypeScript](https://trailbase.io/getting-started/first-ui-app/#tab-panel-78)

-   [Rust](https://trailbase.io/getting-started/first-ui-app/#tab-panel-79)

```
import { defineConfig } from "trailbase-wasm";import { HttpHandler, HttpResponse } from "trailbase-wasm/http";import type { HttpRequest } from "trailbase-wasm/http";import { query } from "trailbase-wasm/db";async function searchHandler(req: HttpRequest): Promise<HttpResponse> {  // Get the query params from the url, e.g. '/search?aroma=4&acidity=7'.  const aroma = req.getQueryParam("aroma") ?? 8;  const flavor = req.getQueryParam("flavor") ?? 8;  const acid = req.getQueryParam("acidity") ?? 8;  const sweet = req.getQueryParam("sweetness") ?? 8;  // Query the database for the closest match.  const rows = await query(    `SELECT Owner, Aroma, Flavor, Acidity, Sweetness         FROM coffee         ORDER BY vec_distance_L2(           embedding, FORMAT("[%f, %f, %f, %f]", $1, $2, $3, $4))         LIMIT 100`,    [+aroma, +flavor, +acid, +sweet],  );  return HttpResponse.json(rows);}export const { initEndpoint, incomingHandler, sqliteFunctionEndpoint } =  defineConfig({    httpHandlers: [HttpHandler.get("/search", searchHandler)],  });
```

Lastly, we need to build the `.wasm` component that we can copy into `<traildepot>/wasm/` for the `trail` binary to pick up:

-   [TypeScript](https://trailbase.io/getting-started/first-ui-app/#tab-panel-71)

-   [Rust](https://trailbase.io/getting-started/first-ui-app/#tab-panel-72)

```


# Build a JavaScript library from our TypeScript endpoint:npx vite build# Build the WASM component:npx jco componentize dist/index.js -w node_modules/trailbase-wasm/wit -o dist/component.wasm# Copy it to our <traildepot>/wasmmkdir -p <traildepot>/wasmcp dist/component.wasm <traildepot>/wasm/
```

That’s it, we’re done with the custom server-side endpoint using vector search to find the best coffee.

With component in our `<traildepot>/wasm` folder and `trail run` up, we can test the public `/search` endpoint:

```
$ curl "http://localhost:4000/search?aroma=8&flavor=8&acidity=8&sweetness=8"[  ["juan luis alvarado romero",7.92,7.58,7.58,8],  ["eileen koyanagi",7.5,7.33,7.58,8],  ...]
```

After setting up our database, vector search and API, we’re mostly done with the TrailBase-specific parts. Just for good measure, we’re also building a simple web UI to consume our API and tie everything neatly together. It’s quick and lets us touch more generally on bundling and deploying web applications with TrailBase. The consumer could equally be a mobile app, some other backend or something entirely different.

Note that this is not a web dev tutorial. The specifics of the UI aren’t the focus. We chose React as a well-known option and kept the implementation to less than 80 lines of code. In case you want to build your own, we recommend [vite](https://vite.dev/guide/) to quickly set up an SPA with your favorite JS framework, e.g.: `npm create vite@latest my-project -- --template react`.

Our provided reference implementation, renders 4 numeric input fields to search for coffee with a certain aroma, flavor, acidity and sweetness score:

```
import { useState, useEffect } from "react";import "./App.css";const Input = (props: {  label: string;  value: number;  update: (v: number) => void;}) => (  <>    <label>{props.label}:</label>    <input      type="number"      step={0.1}      max={10}      min={0}      value={props.value}      onChange={(e) => props.update(e.target.valueAsNumber)}    />  </>);function Table() {  const [aroma, setAroma] = useState(8);  const [flavor, setFlavor] = useState(8);  const [acidity, setAcidity] = useState(8);  const [sweetness, setSweetness] = useState(8);  type Record = [string, number, number, number, number];  const [data, setData] = useState<Record[]>([]);  useEffect(() => {    const URL = import.meta.env.DEV ? "http://localhost:4000" : "";    const params = new URLSearchParams({      aroma: `${aroma}`,      flavor: `${flavor}`,      acidity: `${acidity}`,      sweetness: `${sweetness}`,    });    fetch(`${URL}/search?${params}`).then(async (r) => setData(await r.json()));  }, [aroma, flavor, acidity, sweetness]);  return (    <>      <div className="inputs" style={{ margin: "2rem" }}>        <Input label="Aroma" value={aroma} update={setAroma} />        <Input label="Flavor" value={flavor} update={setFlavor} />        <Input label="Acidity" value={acidity} update={setAcidity} />        <Input label="Sweetness" value={sweetness} update={setSweetness} />      </div>      <div className="table">        <table>          <thead>            <tr>              <th>Owner</th>              <th>Aroma</th>              <th>Flavor</th>              <th>Acidity</th>              <th>Sweetness</th>            </tr>          </thead>          <tbody>            {data.map((row) => (              <tr>                {row.map((d) => (                  <td>{d.toString()}</td>                ))}              </tr>            ))}          </tbody>        </table>      </div>    </>  );}export const App = () => (  <>    <h1>☕ search</h1>    <Table />  </>);
```

We can start a dev-server with the UI from above and hot-reload running:

```
$ npm install && npm dev
```

### Deployment: Putting Everything Together

[Section titled “Deployment: Putting Everything Together”](https://trailbase.io/getting-started/first-ui-app/#deployment-putting-everything-together)

Whether you’ve followed along or skipped to here, we can now put everything together. Let’s start by compiling our `JSX/TSX` web UI down to pure HTML, JS, and CSS artifacts the browser can understand:

```
$ npm install && npm build
```

The artifacts are written to `./dist` and can be served alongside our database as well as custom API by running:

```
$ trail run --public-dir dist
```

You can now check out your fully self-contained app under [http://localhost:4000/](http://localhost:4000/) or browse the coffee data and access logs in the [admin dashboard](http://localhost:4000/_/admin). The admin credentials are logged to the terminal on first start.

All[4](https://trailbase.io/getting-started/first-ui-app/#user-content-fn-4) we need to serve our application in production is:

-   the `trail` binary,

-   the `traildepot` folder containing the data and endpoints,
-   the `dist` folder containing our web app.

At the end of the day it’s just a bunch of hermetic files without transitively depending on a pyramid of shared libraries or requiring other services to be up and running like a separate database server. This makes it very easy to just copy the files over to your server or bundle everything in a single container. `examples/coffee-vector-search/Dockerfile` is an example of how you can both build and bundle using Docker. In fact,

```
$ docker build -t coffee . && docker run -p 4000:4000 coffee
```

will speed-run this entire tutorial by building and starting the app listening on [http://localhost:4000/](http://localhost:4000/).

That’s it. We hope this was a fun little intro to some of TrailBase’s features. There’s more we haven’t touched on: CRUD APIs, auth, admin dash, file uploads, just to name a few. If you have any feedback, don’t hesitate and reach out on [GitHub](https://github.com/trailbaseio/trailbase).

Thanks for making it to the end. Beyond the basic example above, the repository contains a more involved examples, such as:

-   A [Blog](https://github.com/trailbaseio/trailbase/blob/main/examples/blog) with both, a Web and Flutter UI, more complex APIs, authorization and custom user profiles.

-   A collaborative clicker *game* demonstrating server-side rendering (SSR) with popular JS frameworks and *realtime* updates to synchronize state.

Any questions or suggestions? Reach out on GitHub and help us improve the docs. Thanks!

---

1.  If you don’t have `sqlite3` already installed, you can install it using `brew install sqlite`, `apt-get install sqlite3`, or [download](https://www.sqlite.org/download.html) pre-built binaries [↩](https://trailbase.io/getting-started/first-ui-app/#user-content-fnref-1)
    
2.  Migrations are versioned SQL scripts that will be executed by the database on first encounter to programmatically and consistently evolve your database schema and data along with your code. For example, when you add a new column you’ll likely want all your integration tests, development setups, and production deployments to add the column so your application logic has a consistent schema to target. [↩](https://trailbase.io/getting-started/first-ui-app/#user-content-fnref-2)
    
3.  Unless explicitly disabled. [↩](https://trailbase.io/getting-started/first-ui-app/#user-content-fnref-3)
    
4.  For sensitive use-cases, e.g. auth, you’ll also need certificates for integrity and end end-to-end TLS encryption. For less sensitive use cases, such as establishing an authority, you could fall back to TLS termination via a CDN like cloudflare. [↩](https://trailbase.io/getting-started/first-ui-app/#user-content-fnref-4)

---
Source: [TypeScript API, Vector Search & UI](https://trailbase.io/getting-started/first-ui-app/)

# A Movie Data CLI App | TrailBase

In this tutorial, we’ll set up a database with an IMDB test dataset, spin up TrailBase and write a simple client CLI application to query the data using *Record APIs*.

In an effort to demonstrate TrailBase’s loose coupling and the possibility of simply trying out TrailBase with an existing SQLite-based data-focused project, we will also offer an alternative path to bootstrapping the database using the vanilla `sqlite3` CLI.

## Create the Schema

[Section titled “Create the Schema”](https://trailbase.io/getting-started/first-cli-app/#create-the-schema)

By simply starting TrailBase, the migrations in `traildepot/migrations` will be applied, including `U1728810800__create_table_movies.sql`:

```
CREATE TABLE IF NOT EXISTS movies (  rank         INTEGER PRIMARY KEY,  name         TEXT NOT NULL,  year         ANY NOT NULL,  watch_time   INTEGER NOT NULL,  rating       REAL NOT NULL,  metascore    ANY,  gross        ANY,  votes        TEXT NOT NULL,  description  TEXT NOT NULL) STRICT;
```

Note that the only schema requirement for exposing an API is: `STRICT` typing and an integer, UUIDv4 or UUIDv7 primary key column.

The main benefit of relying on TrailBase to apply the above schema as migrations over manually applying the schema yourself, is to:

-   document your database’s schema alongside your code and

-   even more importantly, letting TrailBase bootstrap from scratch and sync-up databases across your dev setup, your colleague’s, every time integration tests run, QA stages, and in production.

That said, TrailBase will happily work on existing datasets, in which case it is your responsibility to provide a SQLite database file that meets expectations expressed as configured TrailBase API endpoints.

Feel free to run:

```
$ mkdir traildepot/data$ sqlite3 traildepot/data/main.db < traildepot/migrations/U1728810800__create_table_movies.sql
```

before starting TrailBase the first time, if you prefer bootstrapping the database yourself.

## Importing the Data

[Section titled “Importing the Data”](https://trailbase.io/getting-started/first-cli-app/#importing-the-data)

After creating the schema above, either manually or starting TrailBase to apply migrations, we’re ready to import the IMDB test dataset. We could now expose an API endpoint and write a small program to first read the CSV file to then write movie database records… and we’ll do that in a little later. For now, let’s start by harnessing the fact that SQLite databases are simply a local file and import the data using the `sqlite3` CLI side-stepping TrailBase:

```
$ sqlite3 traildepot/data/main.dbsqlite> .mode csvsqlite> .import ./data/Top_1000_IMDb_movies_New_version.csv movies
```

There will be a warning for the first line of the CSV, which contains textual table headers rather than data matching our schema. That’s expected. We can validate that we successfully imported 1000 movies by running:

```
sqlite> SELECT COUNT(*) FROM movies;1000
```

With TrailBase up and running (`trail run`), the easiest way to explore your data is go to the admin dashboard under [http://localhost:4000/\_/admin](http://localhost:4000/_/admin) and log in with the credentials provided to you in the terminal upon first start. You can also run `trail user reset-password admin@localhost <new>` to reset the password.

In this tutorial we want to explore more programmatic access and using TrailBase record APIs.

```


# file: traildepot/config.textproto# schema-file: <repo>/crates/core/proto/config.protorecord_apis: [  # ...  {    name: "movies"    table_name: "movies"    acl_world: [READ]    acl_authenticated: [CREATE, READ, UPDATE, DELETE]  }]
```

By adding the above snippet to your configuration (which is already the case for the checked-in configuration) you expose a world-readable API. We’re using the config here but you can also configure the API using the admin dashboard via the [tables view](http://localhost:4000/_/admin/tables?pageIndex=0&pageSize=20&table=movies) and the “Record API” settings in the top right.

Let’s try it out by querying the top-3 ranked movies with less than 120min watch time:

```
curl -g 'localhost:4000/api/records/v1/movies?limit=3&order=rank&filter[watch_time][$lt]=120'
```

You can also use your browser. Either way, you should see some JSON output with the respective movies.

## Writing Data with a Custom CLI

[Section titled “Writing Data with a Custom CLI”](https://trailbase.io/getting-started/first-cli-app/#writing-data-with-a-custom-cli)

Finally, let’s authenticate and use privileged APIs to first delete all movies and then add them back using type-safe APIs rather than `sqlite3`. This may seem silly at first, however, many uses cases will require more complex ingestion strategies such as incremental insertion over time, de-duping against existing records, or access across an auth and process boundary.

Let’s first create the JSON Schema type definitions from the database schema we added above. Note, that the type definition for creation, reading, and updating are all different. Creating a new record requires values for all `NOT NULL` columns w/o a default value, while reads guarantees values for all `NOT NULL` columns, and updates only require values for columns that are being updated. In this tutorial we’ll “cheat” by using the same type definition for reading existing and creating new records, since our schema doesn’t define any default values (except implicitly for the primary key), they’re almost identical.

In preparation for deleting and re-adding the movies, let’s run:

```
$ trail schema movies --mode insert
```

This will output a standard JSON schema type definition file. There’s quite a few code-generators you can use to generate bindings for your favorite language. For this example we’ll use *quicktype* to generate *TypeScript* definitions, which also happens to support some other ~25 languages. You can install it, but for the tutorial we’ll stick with the [browser](https://app.quicktype.io/) version and copy&paste the JSON schema from above.

With the generated types, we can use the TrailBase TypeScript client to write the following program:

```
import { readFile } from "node:fs/promises";import { parse } from "csv-parse/sync";import { initClient } from "trailbase";import type { Movie } from "@schema/movie";const client = initClient("http://localhost:4000");await client.login("admin@localhost", "secret");const api = client.records<Movie>("movies");// Start fresh: delete all existing movies.let cnt = 0;while (true) {  const movies = await api.list({    pagination: {      limit: 100,    },  });  const records = movies.records;  const length = records.length;  if (length === 0) {    break;  }  cnt += length;  for (const movie of records) {    await api.delete(movie.rank!);  }}console.log(`Cleaned up ${cnt} movies`);const file = await readFile("data/Top_1000_IMDb_movies_New_version.csv");const records = parse(file, {  fromLine: 2,  // prettier-ignore  columns: ["rank", "name", "year", "watch_time", "rating", "metascore", "gross", "votes", "description"],});for (const movie of records) {  const record: Movie = {    rank: parseInt(movie.rank),    name: movie.name,    year: movie.year,    watch_time: parseInt(movie.watch_time),    rating: parseFloat(movie.rating),    metascore: movie.metascore,    gross: movie.gross,    votes: movie.votes,    description: movie.description,  };  await api.create(record);}console.log(`Inserted ${records.length} movies`);
```

Thanks for making it to the end. Beyond the basic example above, the repository contains a more involved examples, such as:

-   A [Blog](https://github.com/trailbaseio/trailbase/blob/main/examples/blog) with both, a Web and Flutter UI, more complex APIs, authorization and custom user profiles.

-   A collaborative clicker *game* demonstrating server-side rendering (SSR) with popular JS frameworks and *realtime* updates to synchronize state.

Any questions or suggestions? Reach out on GitHub and help us improve the docs. Thanks!

---
Source: [A Movie Data CLI App](https://trailbase.io/getting-started/first-cli-app/)

# Collaborative Realtime Clicker with Server-Side Rendering | TrailBase

This article is a short introduction to some of TrailBase more advanced features, specifically server-side rendering with a popular JS framework (React, Vue, Svelte, Solid) and *realtime* subscriptions to data changes.

We’ll built a simple *clicker* game, where players can increment a globally shared counter by click a button and updates are automatically send out to all participants.

![screenshot](https://trailbase.io/_astro/screenshot0.C31F2uVJ_Z2cmIgD.webp)

The conclusion of this tutorial is checked into the repository and can be found [here](https://github.com/trailbaseio/trailbase/blob/main/examples/collab-clicker-ssr) or downloaded by running:

```
$ git clone https://github.com/trailbaseio/trailbase$ cd trailbase/examples/collab-clicker-ssr
```

## Creating an SSR Template Project

[Section titled “Creating an SSR Template Project”](https://trailbase.io/getting-started/first-realtime-app/#creating-an-ssr-template-project)

We start by setting up a server-side rendered (SSR) application that will ultimately render in TrailBase’s JS/TS runtime. Because it’s JavaScript there’s no single way to set up a new project, there’s a million good ones and a *few* more questionable ones 😅. For this tutorial we’ll use `vite`, which has gained notable traction and provides templates for most popular frameworks. As for frameworks, we’ll use Solid but the same approach applies to React, Vue, Svelte, Preact, … .

Let’s run:

```
pnpm create vite@latest <project-name>
```

which will bring up a CLI assistant. Navigate through: `Others > create-vite-extra > ssr-solid > TypeScript`. If you feel adventures, you can select any of the other SSR options (React, Svelte, …) or go with JavaScript instead.

With the project template created, we can simply follow the on-screen instructions:

```
cd <project-name>pnpm installpnpm run dev
```

The final command, will start an [express.js](https://expressjs.com/) development server run by Node.js as defined by `<project-name>/server.js`. Opening the [`server.js` implementation](https://github.com/bluwy/create-vite-extra/blob/b03295a95d608d3120b8f620d1df2657eb07811d/template-ssr-solid-ts/server.js#L41-L63), slightly simplified it looks something like:

```
async function handler(req, res) {    const render = (await import('./dist/server/entry-server.js')).render;    // 1. Call render function.    const rendered = await render(req.url);    // 2. Build HTML template.    const html = templateHtml      .replace(`<!--app-head-->`, generateHydrationScript())      .replace(`<!--app-html-->`, rendered.html);    res.status(200).set({ 'Content-Type': 'text/html' }).send(html)}
```

The details are not super important and framework-dependent but in simple terms:

1.  The server first loads and executes a render function defined in `dist/server/entry-server.js`.
2.  Then slices up the [`<project-name>/server.js`](https://github.com/bluwy/create-vite-extra/blob/b03295a95d608d3120b8f620d1df2657eb07811d/template-ssr-solid-ts/index.html) HTML template and inserts two parts:
    -   a serialized “hydration” script in the header,
    -   and the output of the above render function as the document body.

With this express.js server setup and the actual rendering delegated to the respective JS framework, this is really all there is to SSR. In other words, our TrailBase JS/TS setup will simply need to execute the render function, then build and serve the HTML template.

Before we start plumbing, it might be worth taking a quick look at the directory structure: `src/` is where our application code lives, which will be built into the final artifacts under `dist/` by `pnpm build`. For example, the render function is defined in `src/entry-server.tsx` and will be compiled into `/dist/server/entry-server.js`. Besides the `dist/server` artifacts, there are `dist/client` artifacts containing the HTML, CSS and JS intended for the user’s browser. We can serve these simply using `trail run --public-dir=<client-artifacts-path>`.

## Implementing the SSR Handler

[Section titled “Implementing the SSR Handler”](https://trailbase.io/getting-started/first-realtime-app/#implementing-the-ssr-handler)

As discussed above, we ultimately want to execute something akin to:

```
import { render } from "dist/server/entry-server.js";const htmlBody : string = render(/*...*/);
```

to put the body along some hydration script into our `<project-name>/index.html` template.

Let first address a minor obstacle. Running `pnpm build` and looking at the `dist/server/entry-server.js` artifact we can see that the code is non-hermetic depending on framework modules. In order to make our lives easier, let’s inline everything by changing `vite.config.ts` to:

```
export default defineConfig({  plugins: [solid({ ssr: true })],  ssr: {    noExternal: true,  },})
```

Running `pnpm build` again, we have a standalone renderer without external dependencies 👍.

### Building a minimal SSR App

[Section titled “Building a minimal SSR App”](https://trailbase.io/getting-started/first-realtime-app/#building-a-minimal-ssr-app)

We can now start implementing the actual HTTP handler as a WASM component, which can be run by TrailBase. It’s probably easiest to copy an existing WASM component, e.g. `/examples/wasm-guest-ts`.[1](https://trailbase.io/getting-started/first-realtime-app/#user-content-fn-1)

Stripping out all the example code, and reproducing the above behavior we end up with something like:

```
import { defineConfig } from "trailbase-wasm";import { HttpHandler, HttpRequest } from "trailbase-wasm/http";import { readFileSync } from "trailbase-wasm/fs";// IMPORTANT: update to point to your `<project-name>/dist`// This assumes that the WASM guest lives in://   <project-name>/guests/typescript/import { render } from "../../../dist/server/entry-server.js";async function ssr(req: HttpRequest): Promise<string> {  // 1. Call render function.  const rendered = render(req.url());  // 2. Build HTML template.  const template = new TextDecoder().decode(    readFileSync("/dist/client/index.html"));  const html = template    .replace(`<!--app-head-->`, rendered.head ?? "")    .replace(`<!--app-html-->`, rendered.html ?? "");  return html;}export default defineConfig({  httpHandlers: [HttpHandler.get("/", ssr)],});
```

Voila! Last thing, if you copied the WASM guest template to it’s own location, make sure that the `trailbase-wasm` dependency isn’t a workspace dependency but references the latest upstream [package](https://www.npmjs.com/package/trailbase-wasm). Afterwards, you should be able to run `pnpm build` to build a `dist/component.wasm`.

After placing this component into your `<project-name>/traildepot/wasm` and starting with:

```
cd <project_name>trail --data-dir=traildepot run --public-dir=dist/client
```

, we have a simple SSR app running with TrailBase 🎉.

## Building the Clicker App

[Section titled “Building the Clicker App”](https://trailbase.io/getting-started/first-realtime-app/#building-the-clicker-app)

If SSR is what you’re after, the tutorial could end here. If you have a few more minutes, let’s build something a little more fun: a clicker app to collaborative increment a globally shared counter 🤣.

For this we need a few foundational pieces:

1.  Create a table with a single record holding the current global counter value.
2.  A way to forward the counter state from the initial server-side render to the client in a structured manner so we can continue to increment it[2](https://trailbase.io/getting-started/first-realtime-app/#user-content-fn-2).
3.  An API to increment the counter.
4.  Add the actual button and a subscription to get notified whenever someone else increments the counter.

The following sections will cover the major beats but skip over some incrementally evolving glue code to avoid being overly redundant. Hopefully you can work things out with a little help from the compiler. If not, you can find the final product [here](https://github.com/trailbaseio/trailbase/blob/main/examples/collab-clicker-ssr) to read along or after finishing the tutorial.

### 1\. Setting up the Database

[Section titled “1. Setting up the Database”](https://trailbase.io/getting-started/first-realtime-app/#1-setting-up-the-database)

Using TrailBase’s migrations, we can simply add a migration file that will create the schema and the counter entry:

```
CREATE TABLE IF NOT EXISTS counter (  id           INTEGER PRIMARY KEY,  value        INTEGER NOT NULL DEFAULT 0) STRICT;INSERT INTO counter (id, value) VALUES (1, 5);
```

Note, if you’re working with a preexisting TrailBase setup, the timestamp in the file name needs to be larger than your most recent migration.

### 2\. Forwarding Server State

[Section titled “2. Forwarding Server State”](https://trailbase.io/getting-started/first-realtime-app/#2-forwarding-server-state)

We’ll simply serialize our state to JSON and inject it as a simple JS script into the HTML document next to the hydration script.

```
export function render(_url: string, count: number) {  const data = { count } satisfies Clicked;  return {    html: renderToString(() => <App initialCount={count} />),    // Script to set __INITIAL_DATA__ state object on the client from    // serialized server state.    data: `<script>window.__INITIAL_DATA__ = ${JSON.stringify(data)};</script>`,  };}
```

Afterwards we can update the client’s entry-point to read the state object and inject it into the JS app using the appropriate mechanism for your framework choice:

```
hydrate(  () => {    const initialData = window.__INITIAL_DATA__;    return (      // Injecting state into the Solid component.      <App initialCount={initialData?.count ?? 0} />    );  },  document.getElementById('root') as HTMLElement,)
```

We also need to update the handler code to query the current count and wire it into the server-side render function above:

```
import { query } from "trailbase-wasm/db";async function ssr(req: HttpRequest): Promise<string> {  const rows = await query(      "SELECT value FROM counter WHERE id = 1", []);  const count = rows.length > 0 ? (rows[0][0] as number) : 0;  const rendered = render(req.url(), count);  const html = readTemplate()    .replace(`<!--app-head-->`, rendered.head ?? "")    .replace(`<!--app-html-->`, rendered.html ?? "")    .replace(`<!--app-data-->`, rendered.data ?? "");  return html;}
```

### 3\. Counter Increment API

[Section titled “3. Counter Increment API”](https://trailbase.io/getting-started/first-realtime-app/#3-counter-increment-api)

We could use record APIs and first read the current `value` and subsequently write `value+1`, however this would lead to data races potentially loosing concurrent updates and under-counting. Instead we want an atomic database update. For this we create a new TS endpoint in `traildepot/scripts/main.ts`:

```
import { query } from "trailbase-wasm/db";async function clicked(_req: HttpRequest): Promise<string> {  const rows = await query(    "UPDATE counter SET value = value + 1 WHERE id = 1 RETURNING value",    [],  );  const count = rows.length > 0 ? (rows[0][0] as number) : -1;  return JSON.stringify({ count });}export default defineConfig({  httpHandlers: [    HttpHandler.get("/clicked", clicked),    HttpHandler.get("/", ssr),  ],});
```

We’ll see in the following paragraph how this endpoint can be called from `src/App.tsx`.

### 4\. UI & Record Subscription

[Section titled “4. UI & Record Subscription”](https://trailbase.io/getting-started/first-realtime-app/#4-ui--record-subscription)

We simply need to expose the `counter` table through a world-readable record API (using the admin UI or config file):

```


# schema-file: <repo>/crates/core/proto/config.protorecord_apis: [  # ...  {    name: "counter"    table_name: "counter"    acl_world: [READ]  }]
```

Afterwards we can build the UI and use the `trailbase` client library to subscribe as follows:

```
export function App({ initialCount }: { initialCount?: number }) {  const [count, setCount] = createSignal(initialCount ?? 0)  const onClick = () => {    setCount((count) => count + 1);    fetch("/clicked").then(async (response) => {      const clicked = (await response.json()) as Clicked;      if (clicked.count > count()) {        setCount(clicked.count);      }    });  };  onMount(async () => {    const client = new trailbase.Client(window.location.origin);    const api = client.records("counter");    const reader = (await api.subscribe(/*counter_id=*/1)).getReader();    while (true) {      const { done, value } = await reader.read();      if (done) { break; }      const update = value as { Update?: { value?: number } };      const updatedCount = update.Update?.value;      if (updatedCount && updatedCount > count()) {        setCount(updatedCount);      }    }  });  return (    <div class="flex flex-col gap-4 text-neutral-800">      <div>        <button class={buttonStyle} onClick={onClick}>          <img class="size-[256px] m-2" src={logo} />        </button>      </div>      <button class="px-4 py-2" onClick={onClick}>        <span class="p-2 bg-neutral-100 rounded font-bold">          Clicked {count()} times        </span>      </button>    </div>  )}const buttonStyle =  "p-2 rounded-full hover:bg-accent-200 hover:scale-100 active:scale-90 animate-all";
```

At this point you should hopefully have a little collaborative clicker *game* 🎉. If you got lost along the way - apologies . You can check out the final result [here](https://github.com/trailbaseio/trailbase/blob/main/examples/collab-clicker-ssr).

Thanks for making it to the end. Beyond the basic example above, the repository contains a more involved examples, such as:

-   A [Blog](https://github.com/trailbaseio/trailbase/blob/main/examples/blog) with both, a Web and Flutter UI, more complex APIs, authorization and custom user profiles.

Any questions or suggestions? Reach out on GitHub and help us improve the docs. Thanks!

---

1.  For this tutorial we’re going to use the TypeScript template, however the checked-in example does also contain an implementation using [Rust](https://github.com/trailbaseio/trailbase/blob/main/examples/collab-clicker-ssr/guests/rust) embedding QuickJS to execute the render function. [↩](https://trailbase.io/getting-started/first-realtime-app/#user-content-fnref-1)
    
2.  We could technically parse the value out of the rendered DOM, though we’d like to be a bit more robust against future changes to the DOM. [↩](https://trailbase.io/getting-started/first-realtime-app/#user-content-fnref-2)

---
Source: [Collaborative Realtime Clicker with Server-Side Rendering](https://trailbase.io/getting-started/first-realtime-app/)

# Our Goals | TrailBase

TrailBase’s goal is to help address common needs with standard solutions and best-practices, while being simple, fast, avoiding lock-in and not getting in your way.

It’s enough to wrangle your evolving product needs, you shouldn’t also have to fight your platform or be held hostage. There’s never a single best solution for all problems at all scales. Typically, as you scale up you’ll address growing pain points with more specialized solutions. That’s why we believe in the importance of *loose coupling* and *simple*[1](https://trailbase.io/getting-started/goals/#user-content-fn-1), *standard* solutions.

Not wanting to sound like empty marketing speak, we believe that these properties can provide practical, material benefits. For example:

-   TrailBase being a simple single-executable allows for **consistent** setups across development, testing, pre-prod, and prod. In contrast, spinning up a sea of micro-services may be prohibitive for non-prod environments and certainly unit tests. A consistent setup will improve your velocity, help you catch issues sooner, and reduce cognitive overhead.

-   Similarly, it lets you migrate your production deployment more easily, e.g. to a different cloud provider, to address soaring bills, ToS changes and policy requirements such as data governance.
-   Loosely coupled standard solutions make it easier for you to move off TrailBase if necessary, but also makes it easier and lower risk for you to just give it a go both in full or as piecemeal. If you like it, great. If you don’t, …

-   We can address your feedback more quickly to keep making TrailBase better and better ❤️.

Honor to whom honor is due, we’re big fans of both SupaBase and PocketBase. TrailBase tries to be the love child of PocketBase’s architectural simplicity with SupaBase’s coupling sprinkled with a generous dash of performance.

For example, TrailBase does not prescribe an ORMs and gives you untethered access to the underling SQL in line with SupaBase. ORMs often yield pleasing example code but eventually fall apart, sometimes as early as simple joins. Data models and architectural decisions driven by the short-comings of an abstraction are a big smell. That said, ORMs aren’t without merit. Better ones can provide type-safety within their set of constraints. TrailBase attempts to give you the best of both worlds:

-   Type-safe cross-language client bindings leaning into HTTP, JSON and JSON-schemas giving you the freedom to pick the “right” language for the job.

-   And untethered server-side SQL.

In the end, all paths lead to SQL as the only truly cross-platform, cross-database, cross-language solution[2](https://trailbase.io/getting-started/goals/#user-content-fn-2) 😉.

---

1.  Simplicity is contextual: a simple solution to a hard problem will naturally be more involved than a simple solution to a simple problem. Simple solutions are easy to understand but easy solutions aren’t necessarily simple. Easy solutions can substitute clarity for magic and fall apart when straying an inch off the beaten path. Magic solutions will always lead to tight coupling and lock-in. [↩](https://trailbase.io/getting-started/goals/#user-content-fnref-1)
    
2.  [FireBase finally added SQL support 12 years after its introduction](https://firebase.blog/posts/2024/05/introducing-firebase-data-connect/) [↩](https://trailbase.io/getting-started/goals/#user-content-fnref-2)

---
Source: [Our Goals](https://trailbase.io/getting-started/goals/)

# Auth | TrailBase

TrailBase provides core authentication flows: APIs and a basic UI out of the box[1](https://trailbase.io/documentation/auth/#user-content-fn-1). These flows allow your users to log in thus establishing their identity to authorize or deny access, lets them change their email address, reset their password, etc.

At an abstract level, whenever a user signs in, either directly with `email+password` or via an external OAuth2 provider (Google, Microsoft, …), they receive a set of tokens minted by your TrailBase instance. Users or a backend of yours should then attach the *auth* token to their TrailBase API requests to identify themselves. TrailBase will then accept or reject the request based on the user’s authorization.

With this in mind, integrating auth into your application mostly means:

1.  Providing UI flows for users to sign in, log out, change passwords, … . You can either build your own UI using TrailBase’s auth APIs or rely on the built-in UIs mounted at `/_/auth/(login|logout|...)`[1](https://trailbase.io/documentation/auth/#user-content-fn-1).
2.  And managing tokens, e.g. making sure they get attached to request or dropped when the user logs out. The TrailBase client libraries can help you with that.

There are a few considerations, which may affect your choices:

-   Are you building a mobile/desktop or web app or both? If you’re building for mobile or desktop, do the auth UIs need to be native or is ok to open a WebView?

-   If you’re planning to build your own auth UIs for multiple platforms you may need to implement them multiple times.
-   If you’re building something other than a web app and are planning to support sign-in using external OAuth providers, you’ll need a Browser or WebView anyway for users to sign in on the external provider’s site.

The `examples/blog/(web|flutter)` demonstrates how the built-in UIs, including OAuth via WebView, can be used by both web and mobile/desktop apps[2](https://trailbase.io/documentation/auth/#user-content-fn-2).

When using the built-in UIs, the general approach is to send users to `/_/auth/(login|logout|profile)`.

When building your own UIs, login is handled by:

-   [`/api/auth/v1/login`](https://trailbase.io/api/operations/login_handler/) for password auth. It directly exchanges valid credentials for tokens.

-   [`/api/auth/v1/oauth/<PROVIDER_NAME>/login`](https://trailbase.io/api/operations/login_with_external_auth_provider/) for OAuth issuing a redirect to the external provider. The redirect will also contain the *redirect uri* back to your TrailBase instance for the external provider to send your users to upon successful sign-in.

### Authentication Code Flow & PKCE

[Section titled “Authentication Code Flow & PKCE”](https://trailbase.io/documentation/auth/#authentication-code-flow--pkce)

Whenever a native client-side app (mobile, desktop, …) or different-origin web app defers to a web UI[3](https://trailbase.io/documentation/auth/#user-content-fn-4) for their users to sign in, a protocol for exchanging the tokens is needed.

The *authentication code flow* defines such a protocol. Upon successful off-site sign-in with an external provider, users are redirected back,

1.  first to your TrailBase instance at `<YOUR_SITE>/api/auth/v1/oauth/<PROVIDER_NAME>/callback?code=<AUTH_CODE>`
2.  and subsequently to a URI registered and provided by your app via `?redirect_uri=my-app://callback`.

This allows TrailBase to observe the external provider’s auth code and issue one to your app as well. After observing the callback with the auth code[4](https://trailbase.io/documentation/auth/#user-content-fn-5), the app can exchange it, typically alongside another secret, for tokens using the [`/api/auth/v1/token`](https://trailbase.io/api/operations/auth_code_to_token_handler/) endpoint, thus completing the signing.

Proof-Key-for-Code-Exchange (PKCE) provides an elegant way to establish the secondary secret and also protects against man-in-the-middle attacks by infected or malicious browsers/WebViews. *Authentication code flow* with PKCE results in a two-step login procedure:

1.  `login(creds, pkce_code_challenge) -> auth_code`
2.  `upgrade(auth_code, pkce_code_verifier) -> tokens`

where `pkce_code_verifier` is simply a client-generated random secret and `pkce_code_challenge` is a hash thereof. Since only the first step is mediated by an external application (browser or WebView), the subsequent token exchange cannot be intercepted.

To initiate the authentication code flow with PKCE you have to additionally pass:

-   `response_type=code`,

-   `pkce_code_challenge=<urlSafeBase64(sha256(pkce_code_verifier)))>`,
-   `redirect_uri=<TARGET>`, e.g. `custom-app-scheme://callback`,

as inputs to `/api/auth/v1/login` or `/api/auth/v1/oauth/<PROVIDER_NAME>/login`. Note that native apps will need to register the custom scheme first to receive the eventual callback.

TrailBase tries to offer a standard, safe and versatile auth implementation out of the box. It combines:

-   Asymmetric cryptography based on elliptic curves (ed25519)

-   Stateless, short-lived auth tokens (JWT)
-   Stateful, long-lived, opaque refresh tokens.

Breaking this apart, **asymmetric cryptography** means that tokens signed with a private key by the TrailBase “auth server”, which can then be validated by others (“resource servers”) using only the corresponding public key. The **Stateless JWTs** contain metadata that identities the user w/o having to talk to the auth server. Combining the two, other back-ends can authenticate, validate & identify, users hermetically. This is very easy and efficient, however means that hermetic auth tokens cannot be invalidated. A hermetic auth token released into the wild is valid until it expires. To balance the risks and benefits, TrailBase uses short-lived auth tokens expiring frequently[5](https://trailbase.io/documentation/auth/#user-content-fn-3). To avoid burdening users by constantly re-authenticating, TrailBase issues an additional **opaque, stateful refresh token**. Refresh tokens are simply a unique identifier the server keeps track of as sessions. Only refresh tokens that have not been revoked can be exchanged for a new auth token.

![Screenshot of TrailBase's admin dashboard](https://trailbase.io/_astro/_auth.BWt1Jiho_1Fdc1L.svg)

TrailBase currently implements the following auth flows:

-   Email + password based user registration and email verification.

-   User registration using social OAuth providers (Google, …)
-   Login & logout.

-   Change & reset password.
-   Change email.

-   User deletion.
-   Avatar management.

Besides the flows above, TrailBase also ships with a set of simple UIs to support the above flows. By default it’s accessible via the route: `<url>/_/auth/login`. Check out the [demo](https://demo.trailbase.io/_/auth/login). The built-in auth UIs can be disabled with `--disable-auth-ui` in case you prefer rolling your own or have no need web-based authentication.

Strictly speaking, authentication is merely responsible for uniquely identifying who’s on the other side. This only requires a **unique identifier** and one or more **secrets** (e.g. a password, hardware token, …) for the peer to proof they’re them.

Any unique identifier will do: a random string (painful to remember), a phone number, a username, or an email address. Email addresses are a popular choice, since they do double duty as a communication channel letting you reach out to your users, e.g. to reset their password.

Even from a product angle, building an online shop for example, email addresses are the natural choice. Asking your customers to think up and remember a globally unique username adds extra friction especially since you need their email address anyway to send receipts. Additional profile data, like a shipment address, is something you can ask for at a later time and is independent from auth. In contrast, when building a social network, chat app or messaging board, you typically don’t want to leak everyone’s email address. You will likely want an additional, more opaque identifier such as a username or handle.

Long story short, modeling **profile** data is very product dependent. It’s for you to figure out. That said, it is straight forward to join auth data, such as the user’s email address, and custom custom profile data in TrailBase. We suggest creating a separate profile table with a `_user.id` `FOREIGN KEY` primary key column. You can then freely expose profiles as dedicated record API endpoints or join them with other data `_user.id`. The blog example in `<repo>/examples/blog` demonstrates this, joining blog posts with user profiles on the author id to get an author’s name.

## Lifetime Considerations when Persisting Tokens

[Section titled “Lifetime Considerations when Persisting Tokens”](https://trailbase.io/documentation/auth/#lifetime-considerations-when-persisting-tokens)

If you decide to implement your own authentication flows and persist tokens, it’s your responsibility to clean them up appropriately when a user logs out, otherwise users may still appear to be logged in. Specifically, when browsing to `/_/auth/logout` or directly invoking the log-out API (`/api/auth/v1/logout`), the session will be instantly invalidated. In browser environments, cookies carrying tokens will also be removed. Session invalidation results in the refresh token no longer being valid. However, the auth token will remain valid until it expires. In other words, to ensure that users don’t appear as logged in anymore, any auth token you may have persisted should be dropped.

---

1.  Which can be disabled using `--disable-auth-ui`, if you prefer rolling your own or have no need for a web-based authentication UI. [↩](https://trailbase.io/documentation/auth/#user-content-fnref-1) [↩2](https://trailbase.io/documentation/auth/#user-content-fnref-1-2)
    
2.  The approach is similar for any native application. This example uses Flutter and can run both on Mobile (iOS, Android) and Desktop (Windows, MacOS, Linux). [↩](https://trailbase.io/documentation/auth/#user-content-fnref-2)
    
3.  Both for TrailBase’s built-in auth UIs and custom UIs. [↩](https://trailbase.io/documentation/auth/#user-content-fnref-4)
    
4.  An intermediary code is used since tokens can get reasonably large and in-lining them would be brittle as well as interceptable. [↩](https://trailbase.io/documentation/auth/#user-content-fnref-5)
    
5.  A one hour TTL by default. [↩](https://trailbase.io/documentation/auth/#user-content-fnref-3)

---
Source: [Auth](https://trailbase.io/documentation/auth/)

# Endpoints | TrailBase

When building any connected application, eventually you’ll want to call an API endpoint:

1.  to [read/write some data or subscribe to changes](https://trailbase.io/documentation/apis_overview/#record-data-apis),
2.  to run some [server-side application logic](https://trailbase.io/documentation/apis_overview/#custom-endpoints-inside-trailbase).

Especially for application logic, where and how it should run depends on your app, your environment, and external requirements.

For example, for rich client-side applications - such as mobile, desktop, and progressive web apps - it is often a good idea to run inside the user’s device. It is cheap, snappy, privacy-friendly and able to run offline or on a spotty connection. That said, there are very valid reasons to not run everything in an untrusted, resource and battery-limited, hard to update sandbox.

## Record “Data” APIs

[Section titled “Record “Data” APIs”](https://trailbase.io/documentation/apis_overview/#record-data-apis)

Generally, data APIs tend to be limited-scope APIs to perform common operations on your data: **read/list**, **create**, **update** and **delete**. TrailBase provides [Record APIs](https://trailbase.io/documentation/apis_record/), which let you no-code configure such APIs over your `TABLE`s and `VIEW`s. They even allow you to subscribe to data changes in realtime.

If you require more flexibility, the following provides an overview of ways to run arbitrary logic.

## Custom Endpoints inside TrailBase

[Section titled “Custom Endpoints inside TrailBase”](https://trailbase.io/documentation/apis_overview/#custom-endpoints-inside-trailbase)

There are several ways to integrate custom logic into TrailBase, however you can also run logic outside in your [own backend](https://trailbase.io/documentation/apis_overview/#bring-your-own-backend).

Within TrailBase you have the following options:

1.  [JS & TS handlers](https://trailbase.io/documentation/apis_overview/#wasm-handlers-javascript-typescript-or-rust),
2.  [Native Rust handlers](https://trailbase.io/documentation/apis_overview/#rust-handlers).

### WASM Handlers (JavaScript, TypeScript or Rust)

[Section titled “WASM Handlers (JavaScript, TypeScript or Rust)”](https://trailbase.io/documentation/apis_overview/#wasm-handlers-javascript-typescript-or-rust)

TrailBase’s built-in runtime enables wiring custom HTTP endpoints using full ES6 JavaScript, TypeScript or Rust. For more context, check out the dedicated [docs](https://trailbase.io/documentation/apis_js/).

The Rust APIs aren’t yet stable and fairly undocumented. That said, similar to using PocketBase as a Go framework, you can build your own TrailBase binary and register custom [axum](https://github.com/tokio-rs/axum) HTTP handlers written in rust with the main application router, see `/examples/custom-binary`.

## Bring your own Backend

[Section titled “Bring your own Backend”](https://trailbase.io/documentation/apis_overview/#bring-your-own-backend)

The most flexible and de-coupled way of running your own code is to deploy a separate service in front of or alongside TrailBase. This gives you full control over your destiny: language, runtime, scaling, deployment, etc.

TrailBase is designed with the explicit goal of running along a sea of other services. Its stateless tokens using asymmetric crypto make it easy for other resource servers to hermetically authenticate your users. TrailBase’s APIs can be accessed transitively, simply by forwarding users’ [auth tokens](https://trailbase.io/documentation/auth/) [1](https://trailbase.io/documentation/apis_overview/#user-content-fn-1).

Alternatively, for more of a side-car setup you can fall back to accessing the SQLite database directly, both for data access and schema alterations[2](https://trailbase.io/documentation/apis_overview/#user-content-fn-2).

---

1.  We would like to add service accounts in the future to authorize privileged services independent from user-provided tokens or using fake user-accounts for services. [↩](https://trailbase.io/documentation/apis_overview/#user-content-fnref-1)
    
2.  SQLite is running in WAL mode, which allows for parallel reads and concurrent writes. That said, when possible you should probably use the APIs since falling back to raw database access is a priviledge practically reserved to processes with access to a shared file-system. [↩](https://trailbase.io/documentation/apis_overview/#user-content-fnref-2)

---
Source: [Endpoints](https://trailbase.io/documentation/apis_overview/)

# Record APIs | TrailBase

TrailBase’s *Record APIs* allow you to easily configure endpoints exposing your `TABLE`s and `VIEW`s though **type-safe** restful **C**reate**R**ead**U**pdate**D**elete operations, composite list queries and even realtime change subscriptions.

For your data to be exposed via *Record APIs*:

-   `TABLE`s and `VIEW`s need to be `STRICT`ly[1](https://trailbase.io/documentation/apis_record/#user-content-fn-1) typed to guarantee type-safety all the way from your DB records, over JSON schemas, to your client-side language bindings[2](https://trailbase.io/documentation/apis_record/#user-content-fn-2).

-   `TABLE`s and `VIEW`s are further required to have either a `INTEGER`, UUIDv4 or UUIDv7 ([example](https://github.com/trailbaseio/trailbase/blob/f84f6f42e6a740ffad14f4d1787ebb77cca9ab8e/examples/blog/traildepot/migrations/U1725019362__create_articles.sql#L2)) primary key column. Choose based on your requirements. UUIDv4 is completely random, thus hard to guess. UUIDv7 is mostly random but also including a timestamp. `INTEGER` and UUIDv7 both allow for stable sorting and efficient cursor-based pagination.

Record APIs can be configured via the admin dashboard or directly in TrailBase’s configuration file.

An example API setup for managing user profiles:

```


# file: <traildepot>/config.textproto# schema-file: <repo>/crates/core/proto/config.protorecord_apis: [  {    name: "profiles"    table_name: "profiles"    conflict_resolution: REPLACE    acl_authenticated: [READ, CREATE]    create_access_rule: "_REQ_.user = _USER_.id"  },]
```

A quick explanation:

-   The `name` needs to be unique. It’s what is used to access the API via `http://<host>/api/records/v1/name`

-   `table_name` references the `TABLE` or `VIEW` that is being exposed.
-   `conflict_resolution` declares what should happen if a newly created record is conflicting with an existing one.

-   `autofill_missing_user_id_column` lets you omit fields for columns with a foreign key relationship to `_user(id)`. The field will then be filled with the credentials of the authenticated user. In most cases, this should probably be off, this only useful if you cannot explicitly provide the user id yourself, e.g. in a static HTML form.
-   `acl_world` and `acl_authenticated` define that anyone can read avatars but only authenticated users can modify them. The following `access_rules` further narrow mutations to records where the `user` column (or request field for insertions) match. In other words, user X cannot modify user Y’s avatar.

Note that and `TABLE`/`VIEW` can be exposed multiple times as different APIs with different properties.

Access can be controlled through combination of a simple ACL-based system (a matrix of who and what) and custom SQL access rules of the nature: `f(req, user, row) -> bool`. Generally, the ACLs are checked first and then the access rules are evaluated when present.

For example, to validate that the requester provided a secret key and is member of a group `'mygroup'`:

```
(_REQ_.secret = 'foo' AND EXISTS(  SELECT 1 FROM groups  WHERE    groups.member = _USER_.id    AND groups.name = 'mygroup'  ))
```

-   `_REQ_` is an injected sub-query containing a user request’s fields. It is available in the access rules for `CREATE` and `UPDATE` operations. Fields that were either absent in the request or explicitly passed as `null`, will be `NULL`.

-   To check for the presence of a specific field in a `CREATE` or `UPDATE` request, you can use `'field' IN _REQ__FIELDS_`. Note that `_REQ_FIELDS_` may only contain fields with a corresponding column in the underlying `TABLE` or `VIEW`.
-   Similarly, `_ROW_` is a sub-query of the target record. It is available in the access rules for `READ`, `UPDATE`, and `DELETE` operations.

-   Lastly, `_USER_.id` references the id of the currently authenticated user and `NULL` otherwise.

Independently, you can use `VIEW`s to filter which rows and columns of your `TABLE`s should be accessible.

#### Building Access Groups and Capabilities

[Section titled “Building Access Groups and Capabilities”](https://trailbase.io/documentation/apis_record/#building-access-groups-and-capabilities)

As hinted at by the example above, the SQL access rules can be used to build higher-level access protection such as group ACLs or capabilities. What makes the most sense in your case, is very application dependent. The `<repo>/examples/blog` has an “editor” group to control who can write blog posts.

Somewhat on a tangent, group and capability tables can themselves be exposed via Record APIs. This can be used to programmatically manage permissions, e.g. for building a moderation dashboard. When exposing authorization primitives, make sure the permissions are appropriately tight to avoid permission escalations.

`VIEW`s can support a variety of use-cases, e.g.: read-only APIs on a subset of columns, APIs exposing complex joins across many tables, computed values across many columns, etc. Note that computed columns require a top-level `CAST` expression for TrailBase to determine the resulting type and satisfy the type-safety requirements for record APIs, e.g.:

```
CREATE VIEW profile_view AS  SELECT    p.*,    -- The CAST is needed to determine the type of the result.    CAST(IIF(editors.user IS NULL, FALSE, TRUE) AS BOOLEAN) AS editor  FROM profiles AS p    LEFT JOIN editors ON p.user = editors.user;
```

### Write-only columns

[Section titled “Write-only columns”](https://trailbase.io/documentation/apis_record/#write-only-columns)

Columns with names starting with an underscore can be written on insert or updated but are hidden during read/list operations. This is meant as a convenient convention to allow for internal data fields, e.g hiding the record owner in an otherwise public data set or hiding a user’s internal credit rating from their profile. A similar effect could otherwise be achieved by only allowing create/update operations on the table and exposing a subset of columns through a readable `VIEW`. However, this would lead to different API endpoints for read vs create/update.

After setting up your API, TrailBase will expose the following main endpoints[3](https://trailbase.io/documentation/apis_record/#user-content-fn-3):

-   **C**reate: `POST /api/records/v1/<api_name>`

-   **R**ead: `GET /api/records/v1/<api_name>/<url-safe_b64_uuid_or_int>`
-   **U**pdate: `PATCH /api/records/v1/<api_name>/<url-safe_b64_uuid_or_int>`

-   **D**elete: `DELETE /api/records/v1/<api_name>/<url-safe_b64_uuid_or_int>`
-   List: `GET /api/records/v1/<api_name>?<search_params>`

-   Change Subscriptions:  
    `GET /api/records/v1/<api_name>/subscribe/[*|<url-safe_b64_uuid_or_int>]`
-   Schema: `GET /api/records/v1/<api_name>/schema`

All of the endpoints accept requests that are JSON encoded, url-encoded, or `multipart/form-data` encoded, which makes them accessible via rich client-side applications, progressive web apps, and static HTML forms alike.

The create endpoint lets you insert new records and potentially override existing ones depending on conflict resolution strategy.

-   [JS/TS](https://trailbase.io/documentation/apis_record/#tab-panel-16)

-   [Dart](https://trailbase.io/documentation/apis_record/#tab-panel-17)
-   [Swift](https://trailbase.io/documentation/apis_record/#tab-panel-18)

-   [Kotlin](https://trailbase.io/documentation/apis_record/#tab-panel-19)
-   [C#/.NET](https://trailbase.io/documentation/apis_record/#tab-panel-20)

-   [Rust](https://trailbase.io/documentation/apis_record/#tab-panel-21)
-   [Go](https://trailbase.io/documentation/apis_record/#tab-panel-22)

-   [Python](https://trailbase.io/documentation/apis_record/#tab-panel-23)
-   [curl](https://trailbase.io/documentation/apis_record/#tab-panel-24)

```
import type { Client } from "trailbase";export const create = async (client: Client): Promise<string | number> =>  await client.records("simple_strict_table").create({ text_not_null: "test" });
```

The read endpoint lets you read specific records given their id.

-   [JS/TS](https://trailbase.io/documentation/apis_record/#tab-panel-25)

-   [Dart](https://trailbase.io/documentation/apis_record/#tab-panel-26)
-   [Swift](https://trailbase.io/documentation/apis_record/#tab-panel-27)

-   [Kotlin](https://trailbase.io/documentation/apis_record/#tab-panel-28)
-   [C#/.NET](https://trailbase.io/documentation/apis_record/#tab-panel-29)

-   [Rust](https://trailbase.io/documentation/apis_record/#tab-panel-30)
-   [Go](https://trailbase.io/documentation/apis_record/#tab-panel-31)

-   [Python](https://trailbase.io/documentation/apis_record/#tab-panel-32)
-   [curl](https://trailbase.io/documentation/apis_record/#tab-panel-33)

```
import type { Client } from "trailbase";export const read = async (client: Client, id: string | number) =>  await client.records("simple_strict_table").read(id);
```

The update endpoint lets you modify, i.e. partially update, existing records given their id

-   [JS/TS](https://trailbase.io/documentation/apis_record/#tab-panel-34)

-   [Dart](https://trailbase.io/documentation/apis_record/#tab-panel-35)
-   [Swift](https://trailbase.io/documentation/apis_record/#tab-panel-36)

-   [Kotlin](https://trailbase.io/documentation/apis_record/#tab-panel-37)
-   [C#/.NET](https://trailbase.io/documentation/apis_record/#tab-panel-38)

-   [Rust](https://trailbase.io/documentation/apis_record/#tab-panel-39)
-   [Go](https://trailbase.io/documentation/apis_record/#tab-panel-40)

-   [Python](https://trailbase.io/documentation/apis_record/#tab-panel-41)
-   [curl](https://trailbase.io/documentation/apis_record/#tab-panel-42)

```
import type { Client } from "trailbase";export const update = async (  client: Client,  id: string | number,  record: object,) => await client.records("simple_strict_table").update(id, record);
```

-   [JS/TS](https://trailbase.io/documentation/apis_record/#tab-panel-43)

-   [Dart](https://trailbase.io/documentation/apis_record/#tab-panel-44)
-   [Swift](https://trailbase.io/documentation/apis_record/#tab-panel-45)

-   [Kotlin](https://trailbase.io/documentation/apis_record/#tab-panel-46)
-   [C#/.NET](https://trailbase.io/documentation/apis_record/#tab-panel-47)

-   [Rust](https://trailbase.io/documentation/apis_record/#tab-panel-48)
-   [Go](https://trailbase.io/documentation/apis_record/#tab-panel-49)

-   [Python](https://trailbase.io/documentation/apis_record/#tab-panel-50)
-   [curl](https://trailbase.io/documentation/apis_record/#tab-panel-51)

```
import type { Client } from "trailbase";export const remove = async (client: Client, id: string | number) =>  await client.records("simple_strict_table").delete(id);
```

The delete endpoints lets you remove a record given its id.

### List: Filter, Sort and Paginate

[Section titled “List: Filter, Sort and Paginate”](https://trailbase.io/documentation/apis_record/#list-filter-sort-and-paginate)

Using the `GET /api/records/v1/<api_name>?<params>` endpoint and given sufficient permissions one can query records based the given `read_access_rule` and query parameters.

Parameters:

-   Pagination can be controlled via the following query parameters:
    -   `limit=N`, with a built-in default of 50 and a hard limit of 1024 to avoid abuse.
    -   `cursor=<primary key>` to offset into results using a cursor. Significantly less expensive than `OFFSET`\-based pagination.
    -   `offset=N` to offset into results.
    -   `count=true` will yield a `total_count` of records in the result. This can be used together with `limit` and `cursor` to build pagination UIs.
-   Ordering can be controlled using the `order=[[+-]?<column_name>]+` parameter, e.g. `order=created,-rank`, which sorts records based on their `created` column in ascending order first (same as ”+”) and subsequently in descending order by their `rank` column due to the minus prefix.

-   Filtering can be controlled by passing one or more `filter[<column_name>][op]=<value>` parameters. For example, `filter[revenue][$gt]=0` would list records with a positive `revenue` only. Multiple filters on the same column are supported and combined with AND logic, e.g. `filter[date][$gte]=2025-01-01&filter[date][$lte]=2025-12-31` for date ranges.
-   Supported operators are:
    -   **$eq**: equal, which is also the default if no explicit operator is specified, i.e. `?success[$eq]=TRUE` and `?success=TRUE` are identical.
    -   **$ne**: not equal
    -   **$gte**: greater-than-equal
    -   **$gt**: greater-than
    -   **$lte**: less-than-equal
    -   **$lt**: less-than
    -   **$is**: is null or not null, i.e. `?col[$is]=NULL` or `?col[$is]=!NULL`, respectively
    -   **$like**: SQL `LIKE` operator, e.g. `?col[$like]=%something%`
    -   **$re**: SQL `REGEXP` operator, e.g. `?col[$re]=^something$`
    -   **@within**: geospatial `ST_Within` relation, see below.
    -   **@intersects**: geospatial `ST_Intersects` relation, see below.
    -   **@contains**: geospatial `ST_Contains` relation, see below.
-   Parent records, i.e. records pointed to by foreign key columns, can be expanded using the `?expand=<col0>,<col`\>\` parameter, if the respective columns were allow-listed in the API configuration.

-   Specifying the `?geojson=<geo_column_name>` parameter will produce a GeoJSON `FeatureCollection` response instead of the default `ListResponse`. The geometry of the collection’s features is derived from the column specified by `<geo_column_name>`.

#### Geospatial/Geometry Columns

[Section titled “Geospatial/Geometry Columns”](https://trailbase.io/documentation/apis_record/#geospatialgeometry-columns)

The geospatial filer operators: `@within`, `@intersects` and `@contains` can be used on columns tagged as `BLOB` geometry columns, e.g.:

```
CREATE TABLE table_with_geometry (    id         INTEGER PRIMARY KEY,    geometry   BLOB CHECK(ST_IsValid(geometry))) STRICT;
```

This allows for efficient filtering based on a geospatial relationship to a given reference geometry provided in “Well Known Text” format, e.g. `?filter[geometry][@contains]=POINT (11.393 47.268)`.

This can be independently combined with the`?geojson=<geo_column_name>` parameter to produce a GeoJSON `FeatureCollection`response instead of the default `ListResponse`, if desired.

**Date range filtering** - Get all events between two dates:

```
GET /api/records/v1/events?filter[date][$gte]=2025-01-01&filter[date][$lte]=2025-12-31
```

**Numeric range** - Find products within a price range:

```
GET /api/records/v1/products?filter[price][$gte]=10.00&filter[price][$lt]=50.00
```

For a more complex example, to query the top-3 ranked movies with a watch time below 2 hours and “love” in their description:

-   [JS/TS](https://trailbase.io/documentation/apis_record/#tab-panel-56)

-   [Dart](https://trailbase.io/documentation/apis_record/#tab-panel-57)
-   [Swift](https://trailbase.io/documentation/apis_record/#tab-panel-58)

-   [Kotlin](https://trailbase.io/documentation/apis_record/#tab-panel-59)
-   [C#/.NET](https://trailbase.io/documentation/apis_record/#tab-panel-60)

-   [Rust](https://trailbase.io/documentation/apis_record/#tab-panel-61)
-   [Go](https://trailbase.io/documentation/apis_record/#tab-panel-62)

-   [Python](https://trailbase.io/documentation/apis_record/#tab-panel-63)
-   [curl](https://trailbase.io/documentation/apis_record/#tab-panel-64)

```
import type { Client, ListResponse } from "trailbase";export const list = async (client: Client): Promise<ListResponse<object>> =>  await client.records("movies").list({    pagination: {      limit: 3,    },    order: ["rank"],    filters: [      {        column: "watch_time",        op: "lessThan",        value: "120",      },      {        column: "description",        op: "like",        value: "%love%",      },    ],  });
```

The streaming subscribe endpoints lets you listen for changes to tables backing an API or specific records given their id. Change events can be insertions, updates, and deletions.

-   [JS/TS](https://trailbase.io/documentation/apis_record/#tab-panel-52)

-   [Dart](https://trailbase.io/documentation/apis_record/#tab-panel-53)
-   [C#/.NET](https://trailbase.io/documentation/apis_record/#tab-panel-54)

-   [Rust](https://trailbase.io/documentation/apis_record/#tab-panel-55)

```
import type { Client } from "trailbase";export const subscribe = async (client: Client, id: string | number) =>  await client.records("simple_strict_table").subscribe(id);export const subscribeAll = async (client: Client) =>  await client.records("simple_strict_table").subscribe("*");
```

The schema endpoint allows for reading the APIs JSON schema definition. This can be useful for driving external code generation or introspection in general.

Record APIs can also support file uploads and downloads. There’s some special handling in place so that only metadata is stored in the underlying table while the actual files are kept in an object store.

By adding a `TEXT` column with a `CHECK(jsonschema('std.FileUpload'))` constrained to your table definition, you instruct TrailBase to store file metadata as defined by the “std.FileUpload” JSON schema while keeping the contents in a separate object store. Files can then be upload by sending their contents as part of your JSON requests or `multipart/form-data` POST requests. Downloading files is slightly different, since reading the column through record APIs will only yield the metadata. There’s a dedicated GET API endpoint for file downloads:

`/api/records/v1/<api_name>/<url-safe_b64_uuid_or_int>/file/<column_name>`

By default, TrailBase will keep the object store on the local file system under `<traildepot>/uploads`. Alternatively, an S3 bucket can be set up in the [configuration](https://github.com/trailbaseio/trailbase/blob/main/crates/core/proto/config.proto#L111). It’s not yet accessible through the admin dashboard. If you need support for [other storage backends](https://docs.rs/object_store/latest/object_store/#available-objectstore-implementations), let us know.

## Custom JSON Schemas

[Section titled “Custom JSON Schemas”](https://trailbase.io/documentation/apis_record/#custom-json-schemas)

Akin to `std.FileUpload` above, you can register your own nested JSON schemas to be used with column `CHECK`s. For now, the dashboard only allows viewing all registered JSON schemas, however you can register schemas using the configuration:

```
schemas: [  {    name: "simple_schema"    schema:      '{'      '  "type": "object",'      '  "properties": {'      '    "name": { "type": "string" },'      '    "obj": { "type": "object" }'      '  },'      '  "required": ["name"]'      '}'  }]
```

Once registered, schemas can be added as column constraints:

```
CREATE TALE test (    simple    TEXT CHECK(jsonschema('simple_schema')),    -- ...) STRICT;
```

When generating new client-side bindings for a table or view with such nested schemas, they will be included ensuring type-safety all the way to the client-side APIs.

---

1.  By default, SQLite is not strictly typed. Column types merely express affinities unless the table is explicitly created as `STRICT`. [↩](https://trailbase.io/documentation/apis_record/#user-content-fnref-1)
    
2.  Views are more tricky to type strictly being the result of an arbitrary `SELECT` statement. For columns that are mapped 1:1 from a `STRICT`ly typed `TABLE` the type can be infered. For everything else you can use `CAST(col AS <TYPE>)` expressions to assert the types of computed columns. [↩](https://trailbase.io/documentation/apis_record/#user-content-fnref-2)
    
3.  There’s also a few other endpoints, e.g. for downloading files, which will be described further down in the docs. [↩](https://trailbase.io/documentation/apis_record/#user-content-fnref-3)

---
Source: [Record APIs](https://trailbase.io/documentation/apis_record/)

# Custom APIs | TrailBase

On startup TrailBase will automatically load any WASM component, i.e. `*.wasm` files, that it finds in `<traildepot>/wasm`. This can be used to implement arbitrary HTTP APIs with custom handlers.

At this point the documentation is embarrassingly “thin”, take a look at the examples for further context. Some are provided here, more can be found in `/examples` including project templates:

-   TypeScript: [`/examples/wasm-guest-ts`](https://github.com/trailbaseio/trailbase/blob/main/examples/wasm-guest-ts)

-   JavaScript: [`/examples/wasm-guest-js`](https://github.com/trailbaseio/trailbase/blob/main/examples/wasm-guest-js)
-   Rust: [`/examples/wasm-guest-rust`](https://github.com/trailbaseio/trailbase/blob/main/examples/wasm-guest-rust)

### (Java|Type)Script

[Section titled “(Java|Type)Script”](https://trailbase.io/documentation/apis_js/#javatypescript)

The following example demonstrates how to:

-   register a parameterized route with `{table}`,

-   query the database,
-   return a string body or HTTP error.

```
import { defineConfig } from "trailbase-wasm";import { query } from "trailbase-wasm/db";import { HttpHandler, HttpResponse, StatusCode } from "trailbase-wasm/http";import type { HttpRequest } from "trailbase-wasm/http";async function countRecordsHandler(req: HttpRequest): Promise<HttpResponse> {  const table = req.getPathParam("table");  if (!table) {    return HttpResponse.status(      StatusCode.BAD_REQUEST,      `Table not found for '?table=${table}'`,    );  }  const rows = await query(`SELECT COUNT(*) FROM ${table}`, []);  return HttpResponse.text(`count: ${rows[0][0]}`);}export default defineConfig({  httpHandlers: [HttpHandler.get("/count/{table}", countRecordsHandler)],});
```

Another example reading query parameters and producing a JSON response.

```
import { defineConfig } from "trailbase-wasm";import { HttpHandler, HttpResponse } from "trailbase-wasm/http";import type { HttpRequest } from "trailbase-wasm/http";import { query } from "trailbase-wasm/db";async function searchHandler(req: HttpRequest): Promise<HttpResponse> {  // Get the query params from the url, e.g. '/search?aroma=4&acidity=7'.  const aroma = req.getQueryParam("aroma") ?? 8;  const flavor = req.getQueryParam("flavor") ?? 8;  const acid = req.getQueryParam("acidity") ?? 8;  const sweet = req.getQueryParam("sweetness") ?? 8;  // Query the database for the closest match.  const rows = await query(    `SELECT Owner, Aroma, Flavor, Acidity, Sweetness         FROM coffee         ORDER BY vec_distance_L2(           embedding, FORMAT("[%f, %f, %f, %f]", $1, $2, $3, $4))         LIMIT 100`,    [+aroma, +flavor, +acid, +sweet],  );  return HttpResponse.json(rows);}export const { initEndpoint, incomingHandler, sqliteFunctionEndpoint } =  defineConfig({    httpHandlers: [HttpHandler.get("/search", searchHandler)],  });
```

The following example demonstrates how to:

-   register an HTTP route,

-   read query parameters,
-   query the database,

-   and return a JSON response or errors.

```
#![forbid(unsafe_code, clippy::unwrap_used)]#![allow(clippy::needless_return)]#![warn(clippy::await_holding_lock, clippy::inefficient_to_string)]use trailbase_wasm::db::{Value, query};use trailbase_wasm::http::{HttpError, HttpRoute, Json, Request, StatusCode, routing};use trailbase_wasm::{Guest, export};type SearchResponse = (String, f64, f64, f64, f64);async fn search_handler(req: Request) -> Result<Json<Vec<SearchResponse>>, HttpError> {  let (mut aroma, mut flavor, mut acidity, mut sweetness) = (8, 8, 8, 8);  for (param, value) in req.url().query_pairs() {    match param.as_ref() {      "aroma" => aroma = value.parse().unwrap_or(aroma),      "flavor" => flavor = value.parse().unwrap_or(flavor),      "acidity" => acidity = value.parse().unwrap_or(acidity),      "sweetness" => sweetness = value.parse().unwrap_or(sweetness),      _ => {}    }  }  // Query the closest match using vector-search.  let results: Vec<SearchResponse> = query(    r#"      SELECT Owner, Aroma, Flavor, Acidity, Sweetness        FROM coffee        ORDER BY vec_distance_L2(          embedding, FORMAT("[%f, %f, %f, %f]", $1, $2, $3, $4))        LIMIT 100    "#,    [      Value::Integer(aroma),      Value::Integer(flavor),      Value::Integer(acidity),      Value::Integer(sweetness),    ],  )  .await  .map_err(|err| HttpError::message(StatusCode::INTERNAL_SERVER_ERROR, err))?  .into_iter()  .map(|row| {    // Convert to json response.    let Value::Text(owner) = row[0].clone() else {      panic!("invariant");    };    return (      owner,      as_real(&row[1]).expect("invariant"),      as_real(&row[2]).expect("invariant"),      as_real(&row[3]).expect("invariant"),      as_real(&row[4]).expect("invariant"),    );  })  .collect();  return Ok(Json(results));}fn as_real(v: &Value) -> Result<f64, String> {  return match v {    Value::Real(f) => Ok(*f),    _ => Err(format!("Not a real: {v:?}")),  };}// Lastly, implement and export a TrailBase component.struct GuestImpl;impl Guest for GuestImpl {  fn http_handlers() -> Vec<HttpRoute> {    return vec![routing::get("/search", search_handler)];  }}export!(GuestImpl);
```

---
Source: [Custom APIs](https://trailbase.io/documentation/apis_js/)

# Models & Relations | TrailBase

TrailBase gives you full, untethered access to SQLite, as such data is modeled on top of ISO SQL and SQLite concepts. This means data is organized as rows or records across columns of a table as defined by their schema. Relationships between records are expressed by simply referencing other records via their primary key, which works across table boundaries. Data can then be *joined* together within the same database at access or query time. If you’re new to SQL and this sounds abstract, don’t worry it will become clear very soon and SQL is an evergreen useful well beyond TrailBase.

One of the main benefits of SQL databases is that you can define your models based on intrinsic properties of the underlying data and their relations, rather than having to worry about how the data is or will be used in the future. Instead, SQL *queries* let you flexibly define what data is being accessed, how it’s transformed and what’s returned. *How* data is accessed is never explicitly defined and is derived by the [*query optimizer*](https://sqlite.org/optoverview.html). This means, if you discover new use-cases in your data that require combining data in ways that would be slow, you can optimize it after the fact by adding or removing indexes without having to touch the models, the queries, or the downstream code consuming the data 🎉.

### Tables, Schemas & Data Types

[Section titled “Tables, Schemas & Data Types”](https://trailbase.io/documentation/models_and_relations/#tables-schemas--data-types)

When creating a new table to hold your data, you define a table schema telling the database what columns there are, what kind of data they contain, and potential constraints. For example[1](https://trailbase.io/documentation/models_and_relations/#user-content-fn-1),

```
CREATE TABLE post (    id        INTEGER PRIMARY KEY,    created   INTEGER NOT NULL DEFAULT (UNIXEPOCH()),    author    INTEGER NOT NULL REFERENCES _user ON DELETE CASCADE,    title     TEXT    NOT NULL,    body      TEXT    NOT NULL);
```

This creates a table to hold posts in a blog storing an integer creation timestamp, the author, the title and lastly the contents. We also set it up such that an author deleting their account, will cascade deleting their posts as well.

Coming from other SQL databases, it may come as a surprise that despite the data types above SQLite isn’t strictly typed by default, e.g. the `title` column above may hold values other than `TEXT`. SQLite interprets types merely as *affinities* to judge how literals and parameters should be interpreted on insert or or update but will happily accept other values. While “flexible”, this has far reaching consequences on downstream code, now has to deal explicitly with unexpected data types. We therefore encourage working with `STRICT` schemas whenever possible. In fact, TrailBase APIs are type-safe and thus require the underlying tables to be `STRICT`, i.e.:

```
CREATE TABLE post (    id        INTEGER PRIMARY KEY,    -- ...) STRICT;
```

At the fundamental storage-level SQLite supports the following data types: `NULL`, `INTEGER`, `REAL`, `TEXT`, `BLOB`, which all type affinities boil down to. For example, columns with `JSON` or `JSONB` type affinities are stored as `TEXT` or `BLOB`, respectively[2](https://trailbase.io/documentation/models_and_relations/#user-content-fn-2).

When defining `STRICT` tables there’s no affinity, limiting you to SQLite’s fundamental types: `INTEGER`, `BLOB`, `TEXT`, `REAL` in addition to explicit `ANY`s.

### Column Constraints and JSON Schemas

[Section titled “Column Constraints and JSON Schemas”](https://trailbase.io/documentation/models_and_relations/#column-constraints-and-json-schemas)

Beyond SQLite’s fundamental strict types, you can further narrow what cells may contain using column constraints such as `NOT NULL`, `REFERENCES` or `CHECK(...)`.

TrailBase will look for certain constraint and reflect it in the schemas of APIs, i.e. what is being produced during `read` operations, as well as what data is accepted during `create`s and `update`s. For example, in the following we use some TrailBase’s extensions to enforce JSON Schemas on JSON `TEXT` columns:

```
CREATE TABLE my_table (    id          INTEGER PRIMARY KEY,    any_json    TEXT CHECK(is_json(any_json)),    my_json     TEXT CHECK(jsonschema('MyRegisteredJsonSchema', my_json)),    -- or using some standard JSON schemas:    file        TEXT CHECK(jsonschema('std.FileUpload', file)),    files       TEXT CHECK(jsonschema('std.FileUploads', files))) STRICT;
```

These checks will enforce the schema invariants during each insertions or update, thus ensuring that all records conform.

Similar to JSON data types above, TrailBase supports binary “geometry” columns by flagging `BLOB` columns using an `ST_IsValid` constraint as follows:

```
CREATE TABLE table_with_geometry (    id         INTEGER PRIMARY KEY,    geometry   BLOB CHECK(ST_IsValid(geometry))) STRICT;INSERT INTO table_with_geometry (geometry) VALUES (ST_MakeEnvelope(-180, -90, 180, 90));
```

This will update your APIs schemas to expect and produce a GeoJSON `Geometry` whenever interacting with said column during reads and writes.

Storing geometries in the “Well Known Binary” (WKB) format rather than a JSON column as described above, enables the use of `INDEX`es to accelerate certain spatial lookup and filter operations. For example, the `list` API allows specifying filters such as `?filter[geometry][@contains]=POINT (11.393 47.268)` to list records with geometries containing the given point specified in the “Well Known Text” (WKT) format.

### Table Constraints

[Section titled “Table Constraints”](https://trailbase.io/documentation/models_and_relations/#table-constraints)

In addition to the column constraints above, TrailBase is fairly transparent and let you use any of SQLite’s table constraints. For example, we can enforce a uniqueness requirements on tuples:

```
CREATE TABLE fully_qualifed_ids (    prefix    TEXT NOT NULL,    suffix    TEXT NOT NULL,    UNIQUE (prefix, suffix)) STRICT;
```

For a complete list of constraints, check out the [SQLite manual](https://www.sqlite.org/lang_createtable.html).

### Generated Columns

[Section titled “Generated Columns”](https://trailbase.io/documentation/models_and_relations/#generated-columns)

SQLite’s generated columns allow you to either materialized derived columns at modification-time or compute values for virtual columns on the fly. Check out [SQLite manual](https://www.sqlite.org/lang_createtable.html) for comprehensive guidance.

SQL typically distinguishes between three types of relations:

-   1:1 relations, e.g. each user has exactly one user profile.

-   1:M or one-to-many relations, e.g. users may have many blog posts but each post belongs to exactly one user.
-   N:M or many-to-many relations, e.g. a blog post may be tagged with many tags, and each tag can be assigned to many posts.

In practice, **all relations are simply edges, i.e. tuples of the shape `(parent id, child id)`**. There’s some freedom as to where these edges are stored. In case of 1:1 and 1:M relations they can be denormalized into the child record effectively becoming `(primary key, foreign key)`. Alternatively, edges can always be stored in a separate “bridge” table as `(foreign key, foreign key)` edge records. In case of N:M relations, this is even necessary to achieve the required cardinality, since foreign keys can only reference a single record. This is not a limitation of TrailBase but rather common SQL practice. Linking children to their parents individually[2](https://trailbase.io/documentation/models_and_relations/#user-content-fn-2) with foreign keys exposes the relationship to the database allowing actions like `ON DELETE` or `ON UPDATE` to propagate. For example, a user deletion may trigger related data to be deleted automatically.

Let’s look at the following data schema for a blog example,

![Blog relationship example](https://trailbase.io/_astro/_relations.B1BIVWEP_Z1ycLss.svg)

Each block represents a table schema. We can see:

-   a 1:1 relation between users and user profiles,

-   a 1:M relationship between users and posts,
-   and an N:M relationship between posts and tags using the `post_tag` bridge table.

We could have implemented the 1:1 user-profile and 1:M user-post relationships via separate bridge tables with appropriate uniqueness constraints, however pulling the parent key into the child record leads to less indirection.

In order to combine related data we can simply join on the keys. For example to get a list of all users with profiles:

```
SELECT * FROM _user AS U    JOIN profile AS P ON U.id = P.user;
```

To connect posts and tags we have to do two joins across the `post_tag` bridge table:

```
SELECT * FROM post AS P    LEFT JOIN post_tag AS PT ON P.id = PT.post    LEFT JOIN tag AS T ON T.ID = PT.tag;
```

There’s an elephant in the room: while this is all pretty standard fair, at least in SQL land, connecting relations across TrailBase’s record APIs without joins can be a lot more work. Naively, for N:M relations, one would have to expose 3 different APIs including the bridge table, manage their ACLs and then have the client manually stitch the edges.

For simple, single hop child ⇨ parent traversals we can use TrailBase’s builtin *expansions*, i.e. a referenced parent record will be joined and then nested into the child record. To do so, we simply add the foreign key column to the record API’s [*expand*](https://github.com/trailbaseio/trailbase/blob/main/crates/core/proto/config.proto#L278) configuration property. This, in turn, changes the child’s data representation, and thus the API definition, to create an affordance to nest the parent record. Concretely, the API’s JSON schema definition of read responses changes to:

```
type Schema = {  // ...  <foreign_key_col>: {    id: <number | string>,    data?: ParentSchema,  };}
```

Any pre-existing bindings for the API will need to be re-generated or updated.

Subsequently, joins can be requested for any of the configured foreign key columns during read and list operations, e.g.:

```
curl -H "Content-Type: application/json" \  ${SITE}/api/records/v1/post_tag/1?expand=post,tag{  post: {    id: 1,    data: {      id: 1,      author: 'AZUECMTAfqOZJjHfEzAqkA==',      title: 'first post',      body: 'body'    }  },  tag: {    id: 5,    data: {      id: 5,      label: "whimsical"    }  }}
```

For more complex relations and traversals, rather than manually stitching on the client-side, we recommend to push more responsibility to the server. Concretely, we can expose a single API tailored for specific client use-cases implementing a server-side join using `VIEW`s:

```
CREATE VIEW post_tag_view AS SELECT * FROM post AS P    LEFT JOIN post_tag AS PT ON P.id = PT.post    LEFT JOIN tag AS T ON T.ID = PT.tag;
```

More generally, views can be useful to decouple an API definition from the underlying data model. For example, you may want to restructure your data model or APIs while keeping the other stable.

Alternatively, custom JS/TS handlers can provide a more free-form approach to push joining edges and other responsibilities to the server.

---

1.  This is not meant as full SQL tutorial. We’ll keep it simple so hopefully it is clear from context what any statement intends to do. Note further that SQL keywords are case-insensitive. We’ll use all-caps to highlight them. [↩](https://trailbase.io/documentation/models_and_relations/#user-content-fnref-1)
    
2.  This also means than one can use SQLite’s builtin JSON operators on any TEXT column as long as it parses as JSON. [↩](https://trailbase.io/documentation/models_and_relations/#user-content-fnref-2) [↩2](https://trailbase.io/documentation/models_and_relations/#user-content-fnref-2-2)

---
Source: [Models & Relations](https://trailbase.io/documentation/models_and_relations/)

# Migrations | TrailBase

TrailBase provides a schema migration system to coordinate changes across different environments. For example, adding a new table or column may need to happen consistently across multiple environments like dev, CI, pre-prod and production.

## Creating a Migration

[Section titled “Creating a Migration”](https://trailbase.io/documentation/migrations/#creating-a-migration)

On the surface, migrations are simply files containing SQL statements in `traildepot/migrations/` following a naming scheme of `U<timestamp>__<name>.sql`. The quickest way to create a new empty migration is: `trail migration`, which will create an empty file with the current timestamp. Afterwards you can rename the file and add your SQL, e.g.: `CREATE TABLE new_table (id INTEGER PRIMARY KEY) STRICT`. Once satisfied, migrations can be applied either by restarting TrailBase or sending a `SIGHUP` signal to a running instance.

Alternatively, altering the schema via the table explorer in the admin UI will generate migrations for you and instantly apply them.

## Rolling Out Schema Changes to Clients

[Section titled “Rolling Out Schema Changes to Clients”](https://trailbase.io/documentation/migrations/#rolling-out-schema-changes-to-clients)

Schema changes to `TABLES` or `VIEW`s exposed as APIs will automatically change the API definition and thus require special diligence. Especially client-server divergence over columns with `NOT NULL` constraints can lead to breaking API changes. For example, adding a new `NOT NULL` column w/o a `DEFAULT` requires all clients going forward to provide said value, otherwise the server will reject the call. Consequently, some API toolkits like [protobuf](https://protobuf.dev/best-practices/dos-donts/#add-required) strongly advice against or even disallow *required* fields. In other words, adding and removing nullable columns is a lot simpler and safer.

It is your responsibility to ensure that all clients are compatible with both the old and new version of the API at the time of the rollout. For changes with required fields, it will often be easier to add a new version of the API - potentially using `VIEW`s to emulate the old behavior - move your clients over, and ensure that no more out-of-date clients exist that we’re not ok with breaking before removing the old API.

## Reverting Migrations vs Backups

[Section titled “Reverting Migrations vs Backups”](https://trailbase.io/documentation/migrations/#reverting-migrations-vs-backups)

Some schema migration systems allow reverting or undoing migrations. In practice, they are inverse follow-up migration. While this allows reverting schemas to a prior state, it doesn’t allow restoring the actual database state. For example, dropping a table is a destructive operation that results in all of the table’s records being deleted. Reverting the schema will bring back an empty table only.

TrailBase does **not** provide a builtin revert. Schema migrations are append only and move strictly forward in time. They should always be conducted with great care. If a destructive operations has been rolled out all the way to prod, the data is gone. You can still undo the schema change by manually applying an inverse forward migration, i.e. addin a column or table back, but properly undoing the database state will require a restore from backups.

---
Source: [Migrations](https://trailbase.io/documentation/migrations/)

# Type-Safety | TrailBase

TrailBase provides end-to-end type-safety from the database level, through the HTTP APIs, all the way up to the client bindings relying on JSON schemas. It’s worth noting that the JSON schema is derived directly from the database schema as the source of truth meaning that any schema change will be reflected independent of whether they were applied via the admin dashboard, `sqlite3` or other means. This also means that you should regenerate your type definitions after changing the schema. We therefore recommend to integrate type generation into your build process or check the generated types in following your database migrations.

Using JSON schema and relying on off-the-shelf code generation tools, allows to keep the client-libraries very thin making it easy to integrate virtually any language in a type-safe fashion. `/examples/blog` provides a glimpse at using [quicktype](https://quicktype.io/) to generate type-safe TypeScript and Dart APIs.

Type-safety is the main reason why TrailBase APIs require `STRICT`ly typed tables. By default SQLite only has a notion of “type affinity” on inserts and updates, generally allowing any data in any column.

## Generating Types from JSON Schemas

[Section titled “Generating Types from JSON Schemas”](https://trailbase.io/documentation/type_safety/#generating-types-from-json-schemas)

The generated JSON schemas depend on two aspects:

1.  The actual database schema mapping columns and column types to fields and data types in a data structure of your target language.
2.  The specific API operation: `CREATE`, `UPDATE`, `READ`.

Expanding on 2., the notion of default values for columns means that data for `NOT NULL` columns is optional when creating a new record but guaranteed to be present on record read. `UPDATE`s are point updates of existing records, thus only requiring specific column values to be overridden.

Concretely, looking at `/examples/blog`, the data structure for inserting a new blog article is less strict than the equivalent for retrieving an existing article:

```
// Input data type when creating a new article record.export interface NewArticle {  author: string;  body: string;  created?: number;  id?: string;  image?: FileUpload;  // ...}// Result data type when reading an article record.export interface Article {  author: string;  body: string;  created: number;  id: string;  image?: FileUpload;  // ...}
```

## Nested JSON Columns

[Section titled “Nested JSON Columns”](https://trailbase.io/documentation/type_safety/#nested-json-columns)

TrailBase also supports generating type-safe bindings for columns containing JSON data and enforcing a specific JSON schema, see [here](https://trailbase.io/documentation/apis_record/#custom-json-schemas).

---

---
Source: [Type-Safety](https://trailbase.io/documentation/type_safety/)

# Production | TrailBase

Going to production and depending on your requirements, at the mimimum you may want to think about:

-   [TLS termination](https://trailbase.io/documentation/production/#tls-termination)

-   [Locking down access](https://trailbase.io/documentation/production/#locking-down-access)
-   [Email Setup](https://trailbase.io/documentation/production/#email-setup)

-   [Deployment](https://trailbase.io/documentation/production/#deployment)
-   [Introspection](https://trailbase.io/documentation/production/#introspection)

-   [Disaster recovery](https://trailbase.io/documentation/production/#disaster-recovery)

The most important thing alongside ensuring least-priviledge access protection is to set up TLS termination establishing your server authority and ensuring that your users’ traffic is end-to-end encrypted.

TrailBase has built-in support for TLS and will automatically start in HTTPS mode, if it finds:

-   a PEM key file under `<traildepot>/secrets/certs/key.pem`,

-   and a PEM cert file under `<traildepot>/secrets/certs/cert.pem`.

At this point TrailBase does not yet support automated certificate signing and renewal. We therefore recommend using tools like [certbot](https://certbot.eff.org/) in standalone mode to periodically refresh your certificates to avoid accidentally being left w/o a valid one.

You may want to consider using a reverse proxy, e.g. [nginx](https://nginx.org/) or [caddy](https://caddyserver.com/) with first-class *Let’s encrypt* integration[1](https://trailbase.io/documentation/production/#user-content-fn-1). Make sure the proxy sets the `X-Forwarded-For` header to ensure logging and ip-based rate limiting work correctly.

When using a reverse proxy and realtime subscriptions, some extra setup may be needed, e.g.

```
server {    server_name demo.trailbase.io;    listen [::]:443 ssl;    listen 443 ssl;    location / {        # Proxy setup        proxy_pass http://127.0.0.1:<INTERNAL_PORT>/;        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;        # Make SSE streaming work.        proxy_set_header Connection '';        # proxy_http_version 1.1;        chunked_transfer_encoding off;        proxy_buffering off;        proxy_cache off;    }    # TLS Certificates:    ssl_certificate /etc/letsencrypt/live/demo.trailbase.io/fullchain.pem;    ssl_certificate_key /etc/letsencrypt/live/demo.trailbase.io/privkey.pem;    include /etc/letsencrypt/options-ssl-nginx.conf;    ssl_dhparam /etc/letsencrypt/ssl-dhparams.pem;}
```

## Locking Down Access

[Section titled “Locking Down Access”](https://trailbase.io/documentation/production/#locking-down-access)

Following the [principle of least privilege](https://en.wikipedia.org/wiki/Principle_of_least_privilege), users should only be granted as much access as strictly necessary.

Make sure to use record API’s authorization primitives to tighten access to data as much as possible. When applicable, you should consider checking:

-   `_REQ_.<user_id_column> = _USER_.id` on record creation and update,

-   `_ROW_.<user_id_column> = _USER_.id` on record retrieval, update, and deletion

to avoid users impersonating other users to access or alter their records.

Optionally you can move TrailBase’s admin APIs and UIs to a separate, private port using `--admin-address=<IP>:<PORT>` as a precaution to further reduce the public facing surface.

### Protect Configuration

[Section titled “Protect Configuration”](https://trailbase.io/documentation/production/#protect-configuration)

TrailBase’s production configuration should be read-only to protect against accidental changes when you’re one coffee short and intending to change a dev instance instead.

This can be a simple as locking down file permissions or mounting the configuration as read-only if run within a container. In any case, make sure the data directory remains writable.

By default TrailBase will be using your machine’s sendmail setup. This can lead to messages not being sent at all and likely getting stuck in spam filters not coming from a well-known Email server.

You should likely set up TrailBase with an SMTP server that can send Email coming from your domain. If you don’t have an Email provider yet, an option could be Brevo, Mailchimp, SendGrid, … .

Deployment is TrailBase’ strong suite being a single executable. You can reasonably deploy TrailBase by simply copying the executable to your host.

Depending on your and your team’s requirements, you can consider deploying a containerized TrailBase to integrate into your existing container orchestration, e.g. control plane, monitoring, backups, … .

TrailBase’s current introspection can be considered fairly “minimalistic”. Logs can be accessed via the admin UI or the `logs.db`. Also, there is a `/api/healthcheck` endpoint for container orchestrators to probe. You could consider setting up probers probing other endpoints.

In the future we’d like to offer richer telemetry data including the ability for custom handlers to export their own custom metrics.

## Disaster Recovery

[Section titled “Disaster Recovery”](https://trailbase.io/documentation/production/#disaster-recovery)

The simplest option is to mount another local or remote drive and use TrailBase’s periodic backups. However, this may lead to significant data loss in case of a disaster, which may be acceptable for first party content but likely not for user-generated content.

A more comprehensive approach may be to use [Litestream](https://litestream.io/) to continuously replicate your database.

---

1.  TrailBase would like to support auto-rotation of certificates in the future. [↩](https://trailbase.io/documentation/production/#user-content-fnref-1)

---
Source: [Production](https://trailbase.io/documentation/production/)

# PocketBase | TrailBase

Firstly, PocketBase is amazing! It paved the way for single-executable application bases, is incredibly easy-to-use, and a polished experience. Gani, the person behind it, is a mad scientist 🙏.

From a distance PocketBase and TrailBase are both single-executables providing almost identical feature sets: REST APIs, realtime updates, authentication, file storage, a runtime for custom endpoints, admin dashboard…, all on top of SQLite.

For the sake of this comparison, we’ll dive a little deeper to have a closer look at their differences both technically and philosophically.

TrailBase was born out of admiration for PocketBase trying to move the needle in a few areas:

-   Less abstraction and embracing standards (SQL[1](https://trailbase.io/comparison/pocketbase/#user-content-fn-1), a full ES6 runtime through WASM, JWT, UUID) to not get in your way, avoid lock-in and making it easier to adopt TrailBase either fully or as piece-meal as well as getting rid of it if necessary.

-   Untethered access to SQLite[2](https://trailbase.io/comparison/pocketbase/#user-content-fn-2) including features such as recursive CTEs, virtual tables and extensions, e.g., providing vector search and geoip out of the box[3](https://trailbase.io/comparison/pocketbase/#user-content-fn-3), unlocking more use-cases and standard solutions to well-known problems.
-   Be lightweight and fast to rival in-process SQLite performance at least for higher-level languages.

-   Be just as easy to self-host with aspirations to be even easier to manage a fleet of deployments across integration tests, development, and production. We’d also like to eventually tackle replication.
-   Be simple, flexible and portable enough to support data analysis use-cases. Imagine a self-contained data science project that ships an interactive UI with vector search and custom JS extensions alongside its data.

Beyond goals and intentions, let’s look at some of the more practical differences:

### Language & Performance

[Section titled “Language & Performance”](https://trailbase.io/comparison/pocketbase/#language--performance)

PocketBase being written in Go and TrailBase in Rust may be the most instantly visible difference. Preference aside, this will likely matter more to folks who want to use either as a framework rather than the standalone binary or modifying the core.

In practice, both languages are solid, speedy options with rich ecosystems. Though Rust’s lack of a runtime and lower FFI overhead gives it the edge in terms of performance. Measuring we found that TrailBase’s APIs are roughly [10x faster](https://trailbase.io/reference/benchmarks/). This may sound like a lot but is the result of SQLite itself being extremely fast meaning that even small overheads weigh heavily.

Independently, TrailBase offers a WebAssembly runtime over PocketBase’s JavaScript interpreter. This allows for strict state isolation between requests and supports a wide-range of guest languages - currently JS/TS and Rust with more to come. A custom Rust endpoint can be up to 140x faster than a PocketBase JS one.

Both PocketBase and TrailBase allow customization using their built-in runtimes. However, some users may want even more control and built their own binaries using only bits and pieces. This is what we refer to as library or framework use. For this use-case language preference and prior experience of you and your team will likely matter a lot more with PocketBase written in Go and TrailBase in Rust.

Framework use is something PocketBase has allowed for a long time and is really great at. TrailBase technically allows it too, but at this point it really feels more like an afterthought while we focus on the standalone experience. Expect TrailBase to improve significantly in this area.

Looking more closely at the breadth of similar features, various differences emerge. In lieu of trying to enumerating all of these constantly evolving differences, let’s look a some of the nifty tricks that TrailBase has up its sleeve:

-   Support for multiple independent SQLite DBs [4](https://trailbase.io/comparison/pocketbase/#user-content-fn-6).

-   Language independent bindings via JSON-schema with strict type-safety enforced all the way from the client to the database[5](https://trailbase.io/comparison/pocketbase/#user-content-fn-4).
-   A WASM runtime, supporting multiple guest languages for custom endpoints and up to 140x speed-up[6](https://trailbase.io/comparison/pocketbase/#user-content-fn-5).

-   Untethered access to SQLite with all its features and capabilities.
-   First-party client libraries beyond JS/TS and Dart for C#, Kotlin, Swift, Go, Python and Rust.

-   Ships with a simple pre-built auth UI to get you started. You can always graduate to your own. In fact, the first-party one is just a WASM component waiting to be forked.
-   Support for geospatial data and `GeoJSON` APIs.

-   Support for stable more and more efficient cursor-based pagination in addition to `OFFSET`.
-   An admin UI that “works” on small mobile screens 😅.

### Contributing & Licensing

[Section titled “Contributing & Licensing”](https://trailbase.io/comparison/pocketbase/#contributing--licensing)

Both PocketBase and TrailBase are truly open-source: they accept contributions and are distributed under [OSI-approved](https://opensource.org/licenses) licenses. PocketBase is distributed under the permissive MIT license, while TrailBase uses the OSL-3.0 copyleft license. We chose this license over more popular, similar copyleft licenses such as AGPLv3 due to its narrower definition of derivative work that only covers modifications to TrailBase itself. This is similar to GPL’s classpath or LGPL’s linkage exception allowing the use of TrailBase as a framework and JS runtime without inflicting licensing requirements on your original work.

PocketBase is great and both PocketBase and TrailBase are constantly evolving making it hard to give clear guidance on which to pick when. If you can afford the luxury, I’d recommend to give them both a quick spin. After all they’re both incredibly quick and easy to deploy.

In the end, if you’re looking for mileage or framework use-cases you’re likely better off with PocketBase. Otherwise it may be worth giving TrailBase a closer look, especially when flexibility and performance matter.

---

1.  We believe that SQL a ubiquitous evergreen technology, which in of itself is already a high-level abstraction for efficient, unified cross-database access. ORMs, on the other hand, often look great in examples but many fall apart for more complex tasks. They’re certainly bespoke, non-transferable knowledge, and lead to vendor lock-in. [↩](https://trailbase.io/comparison/pocketbase/#user-content-fnref-1)
    
2.  Maybe more in line with SupaBase’s philosophy. We suspect that PocketBase relies on schema metadata by construction requiring alterations to be mediated through PocketBase to keep everything in sync. [↩](https://trailbase.io/comparison/pocketbase/#user-content-fnref-2)
    
3.  All extensions can be built into a small, standalone shared library and imported by vanilla SQLite to avoid vendor lock-in. [↩](https://trailbase.io/comparison/pocketbase/#user-content-fnref-3)
    
4.  This can aid with physical separation and offer a path to overcoming potential locking bottlenecks. [↩](https://trailbase.io/comparison/pocketbase/#user-content-fnref-6)
    
5.  Note that SQLite is not strictly typed by default. Instead column types merely a type affinity for value conversions. [↩](https://trailbase.io/comparison/pocketbase/#user-content-fnref-4)
    
6.  Depends a lot on the guest language and the specific taks in question. 140x is what we measured in heavy computational tasks comparing Goja with Rust->WASM. It’s apples to oranges, yet practically applicable. [↩](https://trailbase.io/comparison/pocketbase/#user-content-fnref-5)

---
Source: [PocketBase](https://trailbase.io/comparison/pocketbase/)

# Supabase | TrailBase

Both Supabase and Postgres are amazing. Comparing either to TrailBase and SQLite, respectively, is challenging given how different they are architecturally.

For one, both Postgres and Supabase are heck of a lot more modular. “Rule 34” of the database world: if you can think of it, there’s a Postgres extension for it. And Supabase does an excellent job at making all that flexibility available without getting in the way and giving you untethered access while further expanding upon it. In many ways, TrailBase is trying to eventually do the same for SQLite: combining PocketBase’s simplicity with Supabase’s layering.

One foundational difference is that Postgres itself is a multi-user, client-server architecture already. Extending it by building a layered services around it, like Supabase did, feels very natural. However, SQLite is neither a multi-user system nor a server. Hence, extending it by embedding it into a monolith, like PocketBase did, feels fairly natural as well. There are ups and downs to either approach. The layered service approach, for example, allows for isolated failure domains and scaling of individual components [1](https://trailbase.io/comparison/supabase/#user-content-fn-1). The monolith, on the other hand, with its lesser need for modularity can have fewer interaction points, fewer moving parts making it fundamentally simpler, cheaper, and [lower overhead (10+x performance difference)](https://trailbase.io/reference/benchmarks).

Ultimately, the biggest difference is that Supabase is a polished product with a lot of mileage under its belt. Our simpler architecture will hopefully let us get there but for now Supabase is our north star.

---

1.  For example, in our performance testing we’ve found that PostgREST, Supabase’s RESTful API layer in front of Postgres, is relatively resource hungry. This might not be an issue since one can simply scale by pointing many independent instances at the same database instance. [↩](https://trailbase.io/comparison/supabase/#user-content-fnref-1)

---
Source: [Supabase](https://trailbase.io/comparison/supabase/)

# Benchmarks | TrailBase

TrailBase is merely the sum of its parts. It’s the result of marrying one of the lowest-overhead languages, one of the fastest HTTP servers, and one of the lightest relational SQL databases, while mostly avoiding extra expenditures. We can expect it to go fast but how fast exactly? Let’s compare it to a few amazing, and certainly more weathered alternatives such as SupaBase, PocketBase, and vanilla SQLite.

Generally benchmarks are tricky, both to do well and to interpret. Benchmarks **never show how fast something *can* go but merely how fast the author managed to make it go**. Micro-benchmarks, especially, offer a key-hole insights, which may be biased and may not apply to your workload.

Performance also doesn’t exist in a vacuum. If something is super fast but doesn’t do what you need it to do, performance is an illusive luxury. Doing less makes it naturally easier to go fast, which is not a bad thing, however means that comparing a highly specialized solution to a more general one may be misleading, unfair or irrelevant for you.

We tried our hardest to give all contenders the best shot[1](https://trailbase.io/reference/benchmarks/#user-content-fn-1) [2](https://trailbase.io/reference/benchmarks/#user-content-fn-4). If you have any suggestions on how to make anyone go faster, make the comparison more apples-to-apples or see any issues, [let us know](https://github.com/trailbaseio/trailbase-benchmark). Even with a chunky grain of salt, we hope the results can provide some interesting insights. In the end, nothing beats benchmarking your own setup and workloads.

## Insertion Benchmarks

[Section titled “Insertion Benchmarks”](https://trailbase.io/reference/benchmarks/#insertion-benchmarks)

*Total Time for 100k Insertions*

The graph shows the overall time it takes to insert 100k messages into a mock *chat-room* table setup, i.e. less is better. Click the labels to toggle individual measurements.

Maybe surprisingly, remote TrailBase is slightly quicker than in-process vanilla SQLite with drizzle and Node.js[3](https://trailbase.io/reference/benchmarks/#user-content-fn-2). This is an apples to oranges comparison and was intended to establish an upper bound on the cost incurred by IPC leaving the process boundary[4](https://trailbase.io/reference/benchmarks/#user-content-fn-3) and adding features like authorization, i.e. more table look-ups.

Looking at the other, more similar setups, the measurement suggests that for this test TrailBase can insert 100k records 170 times faster than Payload[2](https://trailbase.io/reference/benchmarks/#user-content-fn-4), almost 40 times faster than SupaBase[5](https://trailbase.io/reference/benchmarks/#user-content-fn-5), and comfortably 11 times faster than PocketBase [1](https://trailbase.io/reference/benchmarks/#user-content-fn-1).

The total time of inserting a large batch of data tells only part of the story. Let’s have a look at resource consumption to get an intuition for provisioning or footprint requirements, i.e. what kind of machine one would need:

*TrailBase & PocketBase Utilization*

The graph shows the CPU utilization and memory consumption (RSS) of both PocketBase and TrailBase. Squinting, they look fairly similar apart from TrailBase finishing earlier. They load roughly 4 to 5 CPUs, with PocketBase’s utilization being more variable [6](https://trailbase.io/reference/benchmarks/#user-content-fn-6).

In terms of memory consumption, they’re also both fairly similar consuming between 90MB and 150MB making them suitable for a tiny VPS or a toaster. Note that RSS is not an accurate measure of how much memory a process needs but rather how much memory has been allocated from the OS. Allocators will typically retrieve large chunks of memory and only occasionally return memory based on usage, fragmentation and strategy. This is also why the allocated memory doesn’t drop after the load goes away. Independently, fragmentation is a problem where a garbage-collector running compactions can help.

Now shifting to SupaBase, things get a bit more involved due to its [layered architecture](https://supabase.com/docs/guides/getting-started/architecture) including a dozen separate services providing various functionality:

*SupaBase Memory Usage*

Looking at SupaBase’s memory usage, it increased from from roughly 6GB at rest to 7GB fully loaded. This means that out of the box, SupaBase has roughly 50 times the memory footprint of either PocketBase or TrailBase. In all fairness, a lot of SupaBase’s functionality isn’t needed for this benchmark and it might be possible to shed less critical services, e.g. removing *supabase-analytics* would save ~40% of memory. That said, we don’t know how feasible this is in practice.

*SupaBase CPU utilization*

As for CPU usage, one can see it jump up to roughly 9 cores (the benchmark ran on a machine with 8 physical cores and 16 threads: 7840U). Most of the CPUs seem to be consumed by *supabase-rest*, the API frontend, with postgres itself hovering at only about 0.7 cores. Also, *supabase-analytics* definitely seems to be in use.

## Read and Write Latency

[Section titled “Read and Write Latency”](https://trailbase.io/reference/benchmarks/#read-and-write-latency)

Let’s take a closer look at latency distributions. To keep things manageable we’ll focus on PocketBase and TrailBase, which are architecturally simpler and more comparable. Further, we’ll focus on PocketBase’s Dart client, which was slightly faster than the equivalent JS client.

Comparing the Dart clients, both median read and insert latencies were about 5x lower for TrailBase. Curiously, TrailBase is fast enough that we’re being bottlenecked by the client runtime. The minimum latency you can expect from Dart and Node.js is around 3-5ms. Looking at other runtimes, TrailBase’s read latencies for C# were 21x lower compared to PocketBase and 39x for Rust. Insertion latencies were 8x lower for C# and 64x for Rust.

Latencies are generally lower for TrailBase. With sub-millisecond read latencies at full tilt, TrailBase is in the same ballpark as something like Redis, however this is primary data and **not a cache!** Not needing a dedicated cache eliminates an entire class of issues around consistency, invalidation and can greatly simplify a stack.

Looking at the latency distributions we can see that the spread is well contained for TrailBase. For PocketBase, read latencies are well contained. However, insert latencies show a more significant “tail” with the p90 latency being roughly 3 times slower than p50. Slower insertions can take north of 100ms. This may be related to GC pauses, scheduling, or more generally the same CPU variability we observed earlier.

[TrailBase went through a transition from a V8-based runtime to a WASM one, which can support many guest languages such as JS, TS and Rust](https://trailbase.io/blog/switching_to_a_wasm_runtime).

With the new WebAssembly-based runtime, execution of JS relies on bundling an interpreter and thus performance has regressed to be roughly on-par with Goja and other JIT-less engines. However, guests languages that can compile natively to WASM, e.g. Rust, can shine with roughly a 135x speed-up with strong state isolation between requests (the graph’s y-axis is logarithmic).

File systems play an important role for the performance of storage systems, we’ll therefore take a quick at their impact on SQLite/TrailBase’s performance.

Note that the numbers aren’t directly comparable to the ones above, due to being taken on a different machine with more storage options, specifically an AMD 8700G with a 2TB WD SN850x NVMe SSD running a 6.12 kernel.

Interestingly, the read performance appears identical suggesting that caching is at play w/o much real file system interaction. In the future we should rerun with a larger data set to observe the degraded performance for when not everything fits into memory anymore. Yet, most queries being cached is a not too uncommon reality and it’s reassuring to see that caches are indeed working independent of the file system 😅.

The write latencies are bit more interesting. Unsurprisingly modern copy-on-write (CoW) file systems have a bit more overhead. The relative ranking is roughly in line with [Phoronix’](https://www.phoronix.com/review/linux-611-filesystems/2) results[7](https://trailbase.io/reference/benchmarks/#user-content-fn-7), with the added OpenZFS (2.2.7) falling in line with its peers. Also, the differences are attenuated due to the constant overhead TrailBase adds over vanilla SQLite.

We won’t discuss the specific trade-offs and baggage coming with each file system but hope that the numbers can help guide the optimization of your own production setup. In the end its a trade-off between performance, maturity, reliability, physical disc space and feature sets. For example, CoW snapshots may or may not be important to you.

We’re very happy to confirm that TrailBase’s APIs and WASM runtime are quick. The significant performance gap we observed for API access is a consequence of how fast SQLite itself is making even small overheads matter that much more.

With the numbers fresh off the press, prudence is of the essence and ultimately nothing beats benchmarking your own setup and workloads. In any case, we hope this was at least somewhat insightful. Let us know if you see anything that can or should be improved. The benchmarks are available on [GitHub](https://github.com/trailbaseio/trailbase-benchmark).

---

1.  Trying to give PocketBase the best chance, we built v0.25.0 with the latest go compiler (v1.23.5 at the time of writing), the mattn/go-sqlite3 driver (which based on PB’s docs uses a faster C-based SQLite driver) and `GOAMD64=v4` (for less portable but more aggressive CPU optimizations). [↩](https://trailbase.io/reference/benchmarks/#user-content-fnref-1) [↩2](https://trailbase.io/reference/benchmarks/#user-content-fnref-1-2)
    
2.  We picked Payload as representative of popular Node.js CMS, which [itself claims](https://payloadcms.com/blog/performance-benchmarks) to be many times faster than popular options like Strapi or Directus. We were using a v3 pre-release, as recommended, also using the SQLite/drizzle database adapter marked as beta. We manually turned on WAL mode and filed an issue with payload, otherwise stock payload was ~300x slower. That said, we’ve seen drizzle perform very well meaning there’s probably something very wrong here. Given the magnitude, the competition would have likely performed better. [↩](https://trailbase.io/reference/benchmarks/#user-content-fnref-4) [↩2](https://trailbase.io/reference/benchmarks/#user-content-fnref-4-2)
    
3.  Our setup with drizzle and node.js is certainly not the fastest possible. For example, we could drop down to SQLite in C or another low-level language with less FFI overhead. That said, drizzle is a great popular choice which mostly serves as a point-of-reference and sanity check. [↩](https://trailbase.io/reference/benchmarks/#user-content-fnref-2)
    
4.  The actual magnitude on IPC overhead will depend on the communication cost. For the our benchmarks we were using the loopback network device. [↩](https://trailbase.io/reference/benchmarks/#user-content-fnref-3)
    
5.  The SupaBase benchmark setup skips row-level access checks. Technically, this is in its favor from a performance standpoint, however looking at the overall load on its constituents with PG being only a sliver, it probably would not make much of an overall difference nor would PG17’s vectorization, which has been released since the benchmarks were run. That said, these claims deserve re-validation. [↩](https://trailbase.io/reference/benchmarks/#user-content-fnref-5)
    
6.  We’re unsure as to what causes these 1-core swings. Runtime-effects, such as garbage collection, may have an effect, however we would have expected these to show on shorter time-scales. This could also indicate a contention or thrashing issue 🤷. [↩](https://trailbase.io/reference/benchmarks/#user-content-fnref-6)
    
7.  Despite being close, XFS’ and ext4’s relative ranking is swapped, which could be due to a variety of reason like mount options, kernel version, hardware, … [↩](https://trailbase.io/reference/benchmarks/#user-content-fnref-7)

---
Source: [Benchmarks](https://trailbase.io/reference/benchmarks/)

# FAQ | TrailBase

## Who is TrailBase for?

[Section titled “Who is TrailBase for?”](https://trailbase.io/reference/faq/#who-is-trailbase-for)

TrailBase is very flexible and can be a lot to a lot of people. The most prominent use-cases is developers or teams, who want to focus on a client-side experience (mobile app, progressive web app, desktop, …) and need a backend to solve common challenges for them like persistent relational storage, APIs, authentication, file uploads, realtime data updates, logs, background jobs, SQL data analysis… .

Besides its features, TrailBase provides other tangible benefits:

-   As a small portable single-executable it’s easy to deploy *consistently* across environments such as testing, development, and prod. In contrast, spinning up a bunch of services and waiting for them to be healthy may be prohibitive for unit tests leading to inconsistencies lowering the coverage and quality of your tests while slowing you down your overall development.

-   TrailBase is quick, much quicker than many full-stack frameworks. Sub-millisecond response times and high concurrency eliminate the need for dedicated caches. This can simplify your stack and completely eliminating cache invalidation challenges. It may also improve the quality and consistency of your user-facing product.
-   It gives you untethered access to the underlying database allowing you to unleash the full power of SQL or break glass *if and when needed*.

In the end, TrailBase is modular by design, allowing you to use only what you need and combine it with other technologies. For example, you could use it for auth and relational data and combine it with a document store, a queuing system, … .

## Is TrailBase Ready for Production?

[Section titled “Is TrailBase Ready for Production?”](https://trailbase.io/reference/faq/#is-trailbase-ready-for-production)

Yes and no. TrailBase is well tested but is still new and hasn’t seen as much mileage as more weathered solutions. Especially if you’re an enthusiast and working on a project that’s not literally life-or-death, we’re keen to give you hands-on support with quick turnarounds smoothing over any sharp edges. If you’re feeling adventures, TrailBase is incredibly easy to get on and easy to get off, if needed. No matter your experience, we want to improve and very much welcome your honest feedback 🙏.

You can take a look at the early-stage [productionization](https://trailbase.io/documentation/production) docs.

## How is TrailBase Different from PocketBase, Supabase and Others?

[Section titled “How is TrailBase Different from PocketBase, Supabase and Others?”](https://trailbase.io/reference/faq/#how-is-trailbase-different-from-pocketbase-supabase-and-others)

Naturally there’s a lot of overlap but let’s start by saying that we’re also huge fans of Supabase and PocketBase. The former is incredibly versatile, while the latter is incredibly easy and cheap to use. As far as we can tell, PocketBase pioneered the notion of a single-executable, SQLite-based, Firebase-like offering.

*TrailBase tries to combine the flexibility and principled architecture of Supabase with the ease and low-overhead of PocketBase*. We owe a great debt of gratitude to both ❤️.

TrailBase already provides a comprehensive, similar feature set, is super easy to deploy and incredibly [fast](https://trailbase.io/reference/benchmarks). For details, you can check out the more detailed comparisons to both [PocketBase](https://trailbase.io/comparison/pocketbase) and [Supabase](https://trailbase.io/comparison/supabase).

## Scale, Performance and Reliability

[Section titled “Scale, Performance and Reliability”](https://trailbase.io/reference/faq/#scale-performance-and-reliability)

As my product grows in size, will TrailBase scale with me or will I hit a wall eventually? Let’s start by reminding ourselves that the *success*\-problem is a actually great problem to have 🎉.

*Short, hand-wavy answer*: SQLite and TrailBase are incredibly [fast](https://trailbase.io/reference/benchmarks). Depending on your workload you may even be able to go further before eventually facing very similar issues to other databases. Unless you’re handling hundreds of thousands of latency-critical, consistent writes per second, you will be fine 😶‍🌫️[1](https://trailbase.io/reference/faq/#user-content-fn-1).

*Long answer*: in terms of scaling, SQLite and thus TrailBase are very similar to something like Postgres. They allow both for “multi-reader, single-writer” horizontal scaling, i.e. both allow for read replication. The main difference is write-lock granularity, with Postgres having more granular ones. This added complexity may or may not be a benefit for your workload. In practice, SQLite is often taking a sizable lead even for mixed read/write workloads [2](https://trailbase.io/reference/faq/#user-content-fn-2).

There are more “truly” horizontal relational solutions such as [vitess](https://vitess.io/), however they come with their own challenges such as overhead, operational and maintenance costs. When applicable, there’s an inherent simplicity and beauty to vertical scaling. Modern hardware can get you very very far, with not breaking a sweat over tens or even hundreds of thousands of concurrent users.

Multi-tenant setups, i.e. partitioning your database by user, are an advanced way[3](https://trailbase.io/reference/faq/#user-content-fn-3) to shard horizontally using any technology. TrailBase being a small, portable single-executable may simplify such a setup with a separate instance per user.

Keep in mind: there’s no silver bullet. As you approach massive scale, more specialized solutions will come into focus to accelerate specific workflows such as caches, document stores or columnar OLAP stores for analytics. TrailBase explicitly tries to be modular and avoid tight coupling or lock-in. The goal is to let you adopt, extend or even replace TrailBase when and where it makes sense.

Scaling aside, horizontal solutions often provide additional benefits such as disaster-recovery/fail-over or improved edge read latency. Fortunately, both can be achieved with SQLite as well using solutions like [LiteStream](https://litestream.io/) keeping eventually consistent copies of your data. We’re also exploring built-in distribution strategies for the future such as rqlite, hiqlite, … .

## Can I Add Features to TrailBase?

[Section titled “Can I Add Features to TrailBase?”](https://trailbase.io/reference/faq/#can-i-add-features-to-trailbase)

Yes! First take a look at our coarse [roadmap](https://trailbase.io/reference/roadmap), maybe we’re already working on it? Otherwise, don’t hesitate, just open an issue and ask away. We love to hear your thoughts. Contributions are also very welcome, let’s just talk upfront to avoid any surprises. Especially, in the early days we’ll have to see how “things” fit into the roadmap. For example, having a dark mode for the dashboard would be nice but it’s also extra work to maintain while the dashboard is still rapidly changing, so it becomes a question of when.

## Data Import & Export

[Section titled “Data Import & Export”](https://trailbase.io/reference/faq/#data-import--export)

Few requirements: `STRICT` table and an auto-incrementing primary key for collections but the dashboard will work for any table, view, etc. You can simply import and export data with standard SQLite tooling, e.g.:

```
sqlite3 main.db < import.sql
```

Also check out the [getting started](https://trailbase.io/getting-started/first-cli-app) guide.

---

1.  Reaching that level of performance with other more complex, sharded databases isn’t trivial either and comes with its own challenges such as significantly higher operational and maintenance cost. For example, Postgres is great but it [doesn’t scale well horizontally for writes](https://fly.io/blog/globally-distributed-postgres/). We’d probably be looking at something like a sizable [vitess](https://vitess.io/) clusters. [↩](https://trailbase.io/reference/faq/#user-content-fnref-1)
    
2.  We don’t promote any specific benchmarks here, because Postgres and SQLite are architecturally quite different especially when it comes to communication overhead. Many benchmarks compare apples to oranges and we encourage you to do your own research or even better: benchmark your own workload. [↩](https://trailbase.io/reference/faq/#user-content-fnref-2)
    
3.  Affecting your data model and isn’t always applicable. [↩](https://trailbase.io/reference/faq/#user-content-fnref-3)

---
Source: [FAQ](https://trailbase.io/reference/faq/)

---
title: TrailBase Collection
---

# TrailBase Collection

TrailBase collections provide seamless integration between TanStack DB and [TrailBase](https://trailbase.io), enabling real-time data synchronization with TrailBase's self-hosted application backend.

## Overview

[TrailBase](https://trailbase.io) is an easy-to-self-host, single-executable application backend with built-in SQLite, a V8 JS runtime, auth, admin UIs and sync functionality.

The `@tanstack/trailbase-db-collection` package allows you to create collections that:
- Automatically sync data from TrailBase Record APIs
- Support real-time subscriptions when `enable_subscriptions` is enabled
- Handle optimistic updates with automatic rollback on errors
- Provide parse/serialize functions for data transformation

## Installation

```bash
npm install @tanstack/trailbase-db-collection @tanstack/react-db trailbase
```

## Basic Usage

```typescript
import { createCollection } from '@tanstack/react-db'
import { trailBaseCollectionOptions } from '@tanstack/trailbase-db-collection'
import { initClient } from 'trailbase'

const trailBaseClient = initClient(`https://your-trailbase-instance.com`)

const todosCollection = createCollection(
  trailBaseCollectionOptions({
    id: 'todos',
    recordApi: trailBaseClient.records('todos'),
    getKey: (item) => item.id,
  })
)
```

## Configuration Options

The `trailBaseCollectionOptions` function accepts the following options:

### Required Options

- `id`: Unique identifier for the collection
- `recordApi`: TrailBase Record API instance created via `trailBaseClient.records()`
- `getKey`: Function to extract the unique key from an item

### Optional Options

- `schema`: [Standard Schema](https://standardschema.dev) compatible schema (e.g., Zod, Effect) for client-side validation
- `parse`: Object mapping field names to parsing functions that transform data coming from TrailBase
- `serialize`: Object mapping field names to serialization functions that transform data going to TrailBase
- `onInsert`: Handler function called when items are inserted
- `onUpdate`: Handler function called when items are updated
- `onDelete`: Handler function called when items are deleted

## Data Transformation

TrailBase uses different data formats for storage (e.g., Unix timestamps). Use `parse` and `serialize` to handle these transformations:

```typescript
type SelectTodo = {
  id: string
  text: string
  created_at: number // Unix timestamp from TrailBase
  completed: boolean
}

type Todo = {
  id: string
  text: string
  created_at: Date // JavaScript Date for app usage
  completed: boolean
}

const todosCollection = createCollection<SelectTodo, Todo>(
  trailBaseCollectionOptions({
    id: 'todos',
    recordApi: trailBaseClient.records('todos'),
    getKey: (item) => item.id,
    schema: todoSchema,
    // Transform TrailBase data to application format
    parse: {
      created_at: (ts) => new Date(ts * 1000),
    },
    // Transform application data to TrailBase format
    serialize: {
      created_at: (date) => Math.floor(date.valueOf() / 1000),
    },
  })
)
```

## Real-time Subscriptions

TrailBase supports real-time subscriptions when enabled on the server. The collection automatically subscribes to changes and updates in real-time:

```typescript
const todosCollection = createCollection(
  trailBaseCollectionOptions({
    id: 'todos',
    recordApi: trailBaseClient.records('todos'),
    getKey: (item) => item.id,
    // Real-time updates work automatically when
    // enable_subscriptions is set in TrailBase config
  })
)

// Changes from other clients will automatically update
// the collection in real-time
```

## Mutation Handlers

Handle inserts, updates, and deletes by providing mutation handlers:

```typescript
const todosCollection = createCollection(
  trailBaseCollectionOptions({
    id: 'todos',
    recordApi: trailBaseClient.records('todos'),
    getKey: (item) => item.id,
    onInsert: async ({ transaction }) => {
      const newTodo = transaction.mutations[0].modified
      // TrailBase handles the persistence automatically
      // Add custom logic here if needed
    },
    onUpdate: async ({ transaction }) => {
      const { original, modified } = transaction.mutations[0]
      // TrailBase handles the persistence automatically
      // Add custom logic here if needed
    },
    onDelete: async ({ transaction }) => {
      const deletedTodo = transaction.mutations[0].original
      // TrailBase handles the persistence automatically
      // Add custom logic here if needed
    },
  })
)
```

## Complete Example

```typescript
import { createCollection } from '@tanstack/react-db'
import { not } from '@tanstack/db'
import { trailBaseCollectionOptions } from '@tanstack/trailbase-db-collection'
import { initClient } from 'trailbase'
import { z } from 'zod'

const trailBaseClient = initClient(`https://your-trailbase-instance.com`)

// Define schema
const todoSchema = z.object({
  id: z.string(),
  text: z.string(),
  completed: z.boolean(),
  created_at: z.date(),
})

type SelectTodo = {
  id: string
  text: string
  completed: boolean
  created_at: number
}

type Todo = z.infer<typeof todoSchema>

// Create collection
export const todosCollection = createCollection<SelectTodo, Todo>(
  trailBaseCollectionOptions({
    id: 'todos',
    recordApi: trailBaseClient.records('todos'),
    getKey: (item) => item.id,
    schema: todoSchema,
    parse: {
      created_at: (ts) => new Date(ts * 1000),
    },
    serialize: {
      created_at: (date) => Math.floor(date.valueOf() / 1000),
    },
    onInsert: async ({ transaction }) => {
      const newTodo = transaction.mutations[0].modified
      console.log('Todo created:', newTodo)
    },
  })
)

// Use in component
function TodoList() {
  const { data: todos } = useLiveQuery((q) =>
    q.from({ todo: todosCollection })
      .where(({ todo }) => not(todo.completed))
      .orderBy(({ todo }) => todo.created_at, 'desc')
  )

  const addTodo = (text: string) => {
    todosCollection.insert({
      id: crypto.randomUUID(),
      text,
      completed: false,
      created_at: new Date(),
    })
  }

  return (
    <div>
      {todos.map((todo) => (
        <div key={todo.id}>{todo.text}</div>
      ))}
    </div>
  )
}
```

## Learn More

- [TrailBase Documentation](https://trailbase.io/documentation/)
- [TrailBase Record APIs](https://trailbase.io/documentation/apis_record/)
- [Optimistic Mutations](../guides/mutations.md)
- [Live Queries](../guides/live-queries.md)
