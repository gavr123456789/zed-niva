# zed-nin

zed extension for the self hosted niva compiler and its lsp server

## install the server

build the compiler in niva in niva

```sh
java -jar main.jar build --backend=go
cp .niva_go/build/niva_go ~/.niva/niva/bin/niva
```

## install the extension

1) open zed
2) open extensions
3) press install dev extension
4) select this folder

the server is started as `niva lsp`

## disable the old extension

if you also have the old `niva` extension installed, disable it or keep this setting

```json
"languages": {
  "niva": {
    "language_servers": ["nin", "!niva"]
  }
}
```
