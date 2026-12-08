// Package fixture reads the tab-separated fixtures under tests/fixtures.
// Lines that start with '#' are comments. The first other line names the columns.
package fixture

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

// Table is one fixture file: column names and data rows.
type Table struct {
	// Columns are the names from the header row.
	Columns []string
	// Rows are the data rows, each split on tabs.
	Rows [][]string
}

// Read loads path. Blank lines and lines that start with '#' are skipped.
// The first remaining line is the column names. Each later line is one row
// and must have one field per column.
func Read(path string) (*Table, error) {
	data, err := os.ReadFile(path) //nolint:gosec // Internal test helper intentionally reads caller-selected fixture paths.
	if err != nil {
		return nil, err
	}
	lines := strings.Split(string(data), "\n")
	var columns []string
	rows := make([][]string, 0, len(lines))
	for _, line := range lines {
		line = strings.TrimSuffix(line, "\r")
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(line, "\t")
		if columns == nil {
			columns = fields
			continue
		}
		if len(fields) != len(columns) {
			return nil, fmt.Errorf("fixture %s: row has %d fields, want %d", path, len(fields), len(columns))
		}
		rows = append(rows, fields)
	}
	if columns == nil {
		return nil, fmt.Errorf("fixture %s: no column line", path)
	}
	return &Table{Columns: columns, Rows: rows}, nil
}

// Col returns the index of name, or -1 when the column is absent.
func (t *Table) Col(name string) int {
	for i, column := range t.Columns {
		if column == name {
			return i
		}
	}
	return -1
}

// Float parses a numeric field. The marker "-" is absent data: ok is false
// and err is nil. Any other field is parsed as a base-10 float64.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	if err != nil {
		return 0, false, err
	}
	return v, true, nil
}
