cur_year := datetime("%Y")
cc := if os() == "macos" { "clang++" } else { "g++" }
cflags := "-std=c++20 -Wall -Wextra"

default:
    @just --list

cpp question year=cur_year:
    {{ cc }} {{ cflags }} ./{{ year }}/{{ question }}.cpp -o exe
    ./exe

rust question year=cur_year:
    cd ./rs_{{ year }} && cargo run --bin {{ question }}
