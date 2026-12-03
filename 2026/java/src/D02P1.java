void main() {
    Map<Character, Integer> colorOrder = new HashMap<>(Map.of(
            'r', 0,
            'o', 1,
            'y', 2,
            'g', 3,
            'b', 4,
            'v', 5
    ));
    Scanner scanner = new Scanner(System.in);
    String line = scanner.nextLine().trim();
    int totalDistance = 0;
    int currentIndex = 0;
    for (int i = 0; i < line.length(); ++i) {
        int next = colorOrder.get(line.charAt(i));
        totalDistance += Math.floorMod(next - currentIndex - 1, 6) + 1;

        currentIndex = next;
    }
    System.out.println(totalDistance);
}
