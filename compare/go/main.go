package main

import (
	"bytes"
	"encoding/json"
	"io/fs"
	"os"
	"path/filepath"
	"strings"

	"github.com/hashicorp/hcl/v2"
	"github.com/hashicorp/hcl/v2/hclsyntax"
	"github.com/pelletier/go-toml/v2/unstable"
	"mvdan.cc/sh/v3/syntax"
)

type comments struct {
	OK    bool  `json:"ok"`
	Lines []int `json:"lines"`
}

func (c *comments) add(first int, text []byte) {
	last := first + bytes.Count(bytes.TrimRight(text, "\r\n"), []byte("\n"))
	for line := first; line <= last; line++ {
		c.Lines = append(c.Lines, line)
	}
}

func readHCL(source []byte, name string) comments {
	found := comments{Lines: []int{}}
	_, problems := hclsyntax.ParseConfig(source, name, hcl.InitialPos)
	found.OK = !problems.HasErrors()
	tokens, _ := hclsyntax.LexConfig(source, name, hcl.InitialPos)
	for _, token := range tokens {
		if token.Type == hclsyntax.TokenComment {
			found.add(token.Range.Start.Line, token.Bytes)
		}
	}
	return found
}

func readShell(source []byte, name string) comments {
	found := comments{Lines: []int{}}
	parser := syntax.NewParser(syntax.KeepComments(true), syntax.Variant(syntax.LangBash))
	file, err := parser.Parse(bytes.NewReader(source), name)
	if err != nil {
		return found
	}
	found.OK = true
	syntax.Walk(file, func(node syntax.Node) bool {
		comment, ok := node.(*syntax.Comment)
		if ok && !(comment.Hash.Offset() == 0 && strings.HasPrefix(comment.Text, "!")) {
			found.add(int(comment.Hash.Line()), nil)
		}
		return true
	})
	return found
}

func readTOML(source []byte, _ string) comments {
	found := comments{Lines: []int{}}
	parser := unstable.Parser{KeepComments: true}
	parser.Reset(source)
	var visit func(node *unstable.Node)
	visit = func(node *unstable.Node) {
		if node == nil {
			return
		}
		if node.Kind == unstable.Comment {
			found.add(1+bytes.Count(source[:node.Raw.Offset], []byte("\n")), nil)
		}
		for children := node.Children(); children.Next(); {
			visit(children.Node())
		}
	}
	for parser.NextExpression() {
		expression := parser.Expression()
		visit(expression)
		visit(expression.Next())
	}
	found.OK = parser.Error() == nil
	return found
}

func main() {
	readers := map[string]func([]byte, string) comments{
		".tf": readHCL, ".hcl": readHCL, ".tfvars": readHCL,
		".sh": readShell, ".bash": readShell,
		".toml": readTOML,
	}
	root := os.Args[1]
	found := map[string]comments{}
	err := filepath.WalkDir(root, func(path string, entry fs.DirEntry, err error) error {
		read := readers[filepath.Ext(path)]
		if err != nil || entry.IsDir() || read == nil {
			return err
		}
		source, err := os.ReadFile(path)
		if err != nil {
			return err
		}
		name, err := filepath.Rel(root, path)
		found[name] = read(source, path)
		return err
	})
	if err != nil {
		panic(err)
	}
	if err := json.NewEncoder(os.Stdout).Encode(found); err != nil {
		panic(err)
	}
}
