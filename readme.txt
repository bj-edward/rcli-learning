➜  rcli-learning git:(main) ✗ git status
➜  rcli-learning git:(main) ✗ git add .
➜  rcli-learning git:(main) ✗ git commit -a

git remote add origin https://github.com/bj-edward/template.git
git branch -M main
git push -u origin main

➜  rcli-learning git:(main) ✗ pre-commit install
pre-commit installed at .git/hooks/pre-commit

git commit -a
git push

➜  rcli-learning git:(main) ✗ more .github/workflows/build.yml --> github actions
➜  rcli-learning git:(main) ✗ git tag -a v0.1.0

➜  rcli-learning git:(main) ✗ git diff

有的修改不应该污染生产代码，所以提交到另外的分支
➜  rcli-learning git:(main) ✗ git checkout -b chroe/fix-cliff-config
Switched to a new branch 'chroe/fix-cliff-config'

➜  rcli-learning git:(chroe/fix-cliff-config) ✗ git status
➜  rcli-learning git:(chroe/fix-cliff-config) ✗ git add .
➜  rcli-learning git:(chroe/fix-cliff-config) ✗ git commit -a
➜  rcli-learning git:(chroe/fix-cliff-config) ✗ git push origin chore/fix-cliff-config

➜  rcli-learning git:(chroe/fix-cliff-config) ✗ git checkout main
➜  rcli-learning git:(chroe/fix-cliff-config) ✗ git pull


➜  rcli-learning git:(chroe/fix-cliff-config) ✗ cargo add structopt
➜  rcli-learning git:(chroe/fix-cliff-config) ✗ cargo add clap --features derive

----------------------------------------------------
➜  rcli-learning git:(chroe/fix-cliff-config) ✗ cargo run
   Compiling rcli v0.1.0 (/home/zhijli/Development/rust_learning/tyr-rust-bootcamp/rcli-learning)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.28s
     Running `/home/zhijli/Development/.target/debug/rcli`
Usage: rcli <COMMAND>

Commands:
  csv   Show CSV, or convert CSV to other formats
  help  Print this message or the help of the given subcommand(s)

Options:
  -h, --help     Print help
  -V, --version  Print version
➜  rcli-learning git:(chroe/fix-cliff-config) ✗
➜  rcli-learning git:(chroe/fix-cliff-config) ✗
➜  rcli-learning git:(chroe/fix-cliff-config) ✗ cargo run -- csv
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.02s
     Running `/home/zhijli/Development/.target/debug/rcli csv`
error: the following required arguments were not provided:
  --input <INPUT>

Usage: rcli csv --input <INPUT>

For more information, try '--help'.
➜  rcli-learning git:(chroe/fix-cliff-config) ✗ cargo run -- csv -i test.csv
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.02s
     Running `/home/zhijli/Development/.target/debug/rcli csv -i test.csv`
Opts { cmd: Csv(CsvOpts { input: "test.csv", output: "output.json", delimiter: ',', header: true }) }

➜  rcli-learning git:(chroe/fix-cliff-config) ✗ cargo run -- csv -i test.csv
   Compiling rcli v0.1.0 (/home/zhijli/Development/rust_learning/tyr-rust-bootcamp/rcli-learning)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.33s
     Running `/home/zhijli/Development/.target/debug/rcli csv -i test.csv`
error: invalid value 'test.csv' for '--input <INPUT>': File does not exist

For more information, try '--help'.

➜  rcli-learning git:(chroe/fix-cliff-config) ✗ cargo run -- csv -i assets/juventus.csv
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.02s
     Running `/home/zhijli/Development/.target/debug/rcli csv -i assets/juventus.csv`
Opts { cmd: Csv(CsvOpts { input: "assets/juventus.csv", output: "output.json", delimiter: ',', header: true }) }

➜  rcli-learning git:(chroe/fix-cliff-config) ✗ duckdb
v1.1.3 19864453f7
Enter ".help" for usage hints.
Connected to a transient in-memory database.
Use ".open FILENAME" to reopen on a persistent database.
D select * from read_csv('assets/juventus.csv', auto_detect=true);   --> read csv file

➜  rcli-learning git:(chroe/fix-cliff-config) ✗ cargo add csv  --> 另一种读取csv文件的方式是用 csv crate
➜  rcli-learning git:(chroe/fix-cliff-config) ✗ cargo add serde --features derive
➜  rcli-learning git:(chroe/fix-cliff-config) ✗ cargo add anyhow

output to json file
➜  rcli-learning git:(chroe/fix-cliff-config) ✗ cargo add serde-json

➜  rcli-learning git:(chroe/fix-cliff-config) ✗ cargo run -- csv -i assets/juventus.csv --> generate output.json

➜  rcli-learning git:(chroe/fix-cliff-config) ✗ cargo install tokei
➜  rcli-learning git:(chroe/fix-cliff-config) ✗ tokei .  --> 查看当前路径下代码统计

代码重构

➜  rcli-learning git:(chroe/fix-cliff-config) ✗ git status
git add .
git commit -a

➜  rcli-learning git:(chroe/fix-cliff-config) ✗ nvim .gitignore
/home/zhijli/Development/.target
output.json

➜  rcli-learning git:(chroe/fix-cliff-config) ✗ cargo deny check

➜  rcli-learning git:(chroe/fix-cliff-config) ✗ mv deny.toml deny.toml.bak
➜  rcli-learning git:(chroe/fix-cliff-config) ✗ cargo-deny init  --> generate a new deny.toml
➜  rcli-learning git:(chroe/fix-cliff-config) ✗ cargo deny check -d

git status
git add .
git commit -a --> feature: add csv cli support
git push
