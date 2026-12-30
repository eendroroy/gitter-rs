    if ($command -eq 'gitter;run') {
        # The saved commands. It asks the program that was typed.
        $exitCode = $global:LASTEXITCODE
        $typed = $wordToComplete.Trim("'", '"')
        $lines = try { & $commandAst.GetCommandName() completion saved 2>$null } catch { }
        $global:LASTEXITCODE = $exitCode
        foreach ($line in $lines) {
            $name, $about = $line -split "`t", 2
            if (-not $name -or -not $name.StartsWith($typed)) { continue }
            $text = $name
            if ($name -notmatch '^\w[\w.:+/-]*$') {
                $text = "'" + [CodeGeneration]::EscapeSingleQuotedStringContent($name) + "'"
            }
            if (-not $about) { $about = $name }
            [CompletionResult]::new($text, $name, [CompletionResultType]::ParameterValue, $about)
        }
    }

