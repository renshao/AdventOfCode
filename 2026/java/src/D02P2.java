void main() {
    Map<Character, Integer> colorOrder = new HashMap<>(Map.of(
            'r', 0,
            'o', 1,
            'y', 2,
            'g', 3,
            'b', 4,
            'v', 5
    ));
    Map<Character, Integer> colorCount = new HashMap<>(Map.of(
            'r', 0,
            'o', 0,
            'y', 0,
            'g', 0,
            'b', 0,
            'v', 0
    ));
    Scanner scanner = new Scanner(System.in);
    String line = scanner.nextLine().trim();

    for (int i = 0; i < line.length(); ++i) {
        colorCount.merge(line.charAt(i), 1, Integer::sum);
    }
    char[] colors = new char[] {'r', 'v', 'b', 'g', 'y', 'o'};
    int totalDistance = 0;
    int currentIndex = 0;
    for (char c : colors) {
        int count = colorCount.get(c);
        for (int i = 0; i < count; ++i) {
            int next = colorOrder.get(c);
            totalDistance += Math.floorMod(next - currentIndex - 1, 6) + 1;
            currentIndex = next;
        }
    }

    System.out.println(totalDistance);
}
