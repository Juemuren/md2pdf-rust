[default]
default:
    just --list

build:
    cargo build

build-release:
    cargo build --release

run file:
    cargo run -- -i "{{file}}" -o "{{without_extension(file)}}.pdf" -c config.yaml

test-debug file: build
    ./target/debug/md2pdf -i "{{file}}" -o "{{without_extension(file)}}.pdf" -c config.yaml

generate-example filename: (test-debug "README.md")
    pdftoppm -png README.pdf images/{{filename}} -f 1 -l 1