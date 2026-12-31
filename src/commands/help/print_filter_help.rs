use crate::cli::CLAP_STYLE;
use crate::print;

macro_rules! help_template {
    () => {
"\
{header}Filter Syntax Help{header:#}

{usage}Description:{usage:#}
  Filter expressions allow you to select repositories based on various criteria.
  You can combine multiple filter clauses using boolean logic.

{usage}General Syntax:{usage:#}
  {literal}<filter_clause> && <filter_clause>{literal:#}   - Combines expressions with logical AND.
  {literal}<filter_clause> || <filter_clause>{literal:#}   - Combines expressions with logical OR.
  {literal}! <filter_clause>{literal:#}                    - Negates a filter clause or an expression.
  {literal}(<expression>){literal:#}                       - Groups expressions.

  Example: {literal}name:project+ && (branch:dev || branch:feature+){literal:#}

{usage}Filter Clause Format:{usage:#}
  A filter clause follows the format: {literal}[!] <prefix>:<value_pattern>{literal:#}

{header}Prefixes:{header:#}
  - {literal}path{literal:#}       Filters by the folder that contains the repository, relative to the workspace, with a {literal}/{literal:#} at the end.
  - {literal}name{literal:#}       Filters by the name of the repository.
  - {literal}branch{literal:#}     Filters by the current branch name.
  - {literal}branches{literal:#}   Filters by the names of all local branches, whichever is current. {literal}branches:{literal:#} matches any.
  - {literal}default{literal:#}    Filters by whether the current branch is the default one of the remote. (Takes no value. ie. - {literal}default:{literal:#})
  - {literal}dirty{literal:#}      Filters by uncommitted changes. (Takes no value. ie. - {literal}dirty:{literal:#})
  - {literal}changes{literal:#}    Filters by the number of files with uncommitted changes.
  - {literal}bare{literal:#}       Filters by bare status. (Takes no value. ie. - {literal}bare:{literal:#})
  - {literal}shallow{literal:#}    Filters by shallow clones, which lack older commits. (Takes no value. ie. - {literal}shallow:{literal:#})
  - {literal}language{literal:#}   Filters by top language used.
  - {literal}has{literal:#}        Filters by a file or directory in the working tree, e.g. {literal}has:Cargo.toml{literal:#}. Takes a path, and no {literal}+{literal:#}.
  - {literal}active{literal:#}     Filters by the age of the last commit.(See: {usage}Active Filter Value Patterns{usage:#})
  - {literal}ahead{literal:#}      Filters by commits ahead of upstream. (See: {usage}Count Value Patterns{usage:#})
  - {literal}behind{literal:#}     Filters by commits behind upstream.
  - {literal}unpushed{literal:#}   Filters by commits of all local branches that are on no remote.
  - {literal}fetched{literal:#}    Filters by the time since the last fetch, with the patterns of {literal}active{literal:#}. Use {literal}!fetched:<7d{literal:#} for old and unknown ones.
  - {literal}upstream{literal:#}   Filters by the upstream of the current branch, e.g. {literal}upstream:origin/main{literal:#}; {literal}upstream:{literal:#} matches any,
               and {literal}upstream:gone{literal:#} one that was deleted.
  - {literal}tag{literal:#}        Filters by the tags on the current commit. {literal}tag:{literal:#} matches any, and {literal}tag:untagged{literal:#} repositories without one there.
  - {literal}tags{literal:#}       Filters by the names of all tags, on whichever commit. {literal}tags:{literal:#} matches any.
  - {literal}release{literal:#}    Filters by the latest tag in the history of the current branch, e.g. {literal}release:v1.+{literal:#}; {literal}release:{literal:#} matches any,
               and {literal}release:untagged{literal:#} repositories without one.
  - {literal}unreleased{literal:#} Filters by commits after that tag.
  - {literal}label{literal:#}      Filters by a label from the metafile. {literal}label:{literal:#} matches any.
  - {literal}worktree{literal:#}   Filters by the main repository of a linked worktree, with {literal}--worktrees{literal:#}. {literal}worktree:{literal:#} matches any.
  - {literal}stash{literal:#}      Filters by number of stash entries.
  - {literal}state{literal:#}      Filters by in-progress operation, e.g. {literal}state:rebase{literal:#}; {literal}state:{literal:#} matches any.
  - {literal}remote{literal:#}     Filters by the fetch url of any remote.
  - {literal}author{literal:#}     Filters by name or email of the latest commit author.
  - {literal}user{literal:#}       Filters by the name or email that Git would use for a new commit. {literal}user:{literal:#} matches any.

{header}Value Patterns:{header:#}
  - {literal}value{literal:#}    Exact match.
  - {literal}value+{literal:#}   Starts with {literal}value{literal:#} (prefix match).
  - {literal}+value{literal:#}   Ends with {literal}value{literal:#} (suffix match).
  - {literal}+value+{literal:#}  Contains {literal}value{literal:#} (substring match).

  Quote values containing spaces or {literal}( ) & | !{literal:#}, keeping {literal}+{literal:#} outside the quotes.
  Ex: {literal}-f 'author:\"Ada Lovelace\" || author:+\"van R\"+'{literal:#}

{usage}Active Filter Value Patterns:{usage:#}
  These patterns are used with the {literal}active{literal:#} prefix to filter by commit age, and with {literal}fetched{literal:#}.
  Duration units: {literal}y{literal:#} (years), {literal}mo{literal:#} (months), {literal}d{literal:#} (days), {literal}h{literal:#} (hours), {literal}mi{literal:#} (minutes), {literal}s{literal:#} (seconds).
  Units can be combined (e.g., {literal}1y3mo2d{literal:#}).

  - {literal}<duration{literal:#}  Last commit was less than the specified duration ago. Ex: {literal}active:<7d{literal:#} (last commit within the last 7 days).
  - {literal}>duration{literal:#}  Last commit was more than the specified duration ago. Ex: {literal}active:>1mo{literal:#} (last commit older than 1 month).
  - {literal}duration{literal:#}   Last commit was the specified duration ago, within one minute. Ex: {literal}active:14d{literal:#} (last commit 14 days ago, within one minute).

{usage}Count Value Patterns:{usage:#}
  For {literal}changes{literal:#}, {literal}ahead{literal:#}, {literal}behind{literal:#}, {literal}unpushed{literal:#}, {literal}unreleased{literal:#} and {literal}stash{literal:#}: {literal}N{literal:#}, {literal}>N{literal:#}, {literal}<N{literal:#}, or empty for more than zero.
  Repositories without an upstream never match {literal}ahead{literal:#} or {literal}behind{literal:#}, and those without a tag never {literal}unreleased{literal:#}.

{header}Examples:{header:#}
  - {literal}name:my-repo{literal:#}                 Matches repositories with the exact name {literal}my-repo{literal:#}.
  - {literal}path:src/projects+{literal:#}           Matches repositories in a folder whose relative path starts with {literal}src/projects{literal:#}.
  - {literal}branch:+main{literal:#}                 Matches repositories whose current branch ends with {literal}main{literal:#}.
  - {literal}name:+feature+{literal:#}               Matches repositories whose name contains {literal}feature{literal:#}.
  - {literal}active:<7d{literal:#}                   Matches repositories with a last commit within the last 7 days.
  - {literal}active:>1y3mo{literal:#}                Matches repositories with a last commit older than 1 year and 3 months.
  - {literal}name:repo1 || name:repo2{literal:#}     Matches repositories named {literal}repo1{literal:#} OR {literal}repo2{literal:#}.
  - {literal}name:project+ && branch:main{literal:#} Matches repositories whose name starts with {literal}project{literal:#} AND are on the {literal}main{literal:#} branch.
  - {literal}!branch:main{literal:#}                 Matches repositories that are NOT on the {literal}main{literal:#} branch.
  - {literal}!(name:test+ || name:temp+){literal:#}  Matches repositories whose name does NOT start with {literal}test{literal:#} OR {literal}temp{literal:#}.
  - {literal}path:backend+ && (branch:dev || branch:feature+){literal:#}
                                 Matches backend repositories that are on the {literal}dev{literal:#} branch OR a branch starting with {literal}feature{literal:#}.
"
    };
}

pub fn print_filter_help() {
    let header = CLAP_STYLE.get_header();
    let usage = CLAP_STYLE.get_usage();
    let literal = CLAP_STYLE.get_literal();

    print!(help_template!(), header = header, usage = usage, literal = literal);
}
