index($0, text) > 0 && (start == 0 || index($0, text) == 1) {
	count++
}

END {
	print count + 0
}
