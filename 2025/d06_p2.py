import sys

grids = []

lines = []
max_line_length = 0
# Read all lines and keep track of the max line length
for line in sys.stdin:
    line = line.rstrip()
    lines.append(line)
    if len(line) > max_line_length:
        max_line_length = len(line)
lines_count = len(lines)

for line in lines:
    char_list = list(line)
    # Fill char_list with whitespace so each list is same length
    for i in range(0, max_line_length - len(char_list)):
        char_list.append(' ')
    grids.append(char_list)

total = 0
current_question_answer = 0

# Iterate each column
for c in range(max_line_length):
    sign = grids[lines_count - 1][c]
    if sign == '*':
        current_question_answer = 1
    elif sign == '+':
        current_question_answer = 0

    current_sign = sign

    # read the number
    digits = ""
    for i in range(lines_count - 1):
        digits += lines[i][c]
    print(digits)