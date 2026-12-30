    # The saved commands. It asks the program that was typed.
    fn saved {
        try {
            (external $words[0]) completion saved 2>$os:dev-null | from-lines | each {|line|
                var name about = (str:split &max=2 "\t" $line)
                cand $name $about
            }
        } catch e { }
    }
