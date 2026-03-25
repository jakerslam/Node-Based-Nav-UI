# Software Requirements Specification (SRS)

## 1. Purpose
Define functional and non-functional requirements for a node-based file navigation UI intended for eventual OS integration.

## 2. Scope
The system presents a topological, radial navigation view rooted at the current directory. It supports interactive traversal into child directories, returning to parent directories, and opening files. This is a research prototype with OS-grade architecture constraints.

## 3. Definitions
- **Node**: Visual circle representing a file or directory.
- **Center Node**: The current directory, shown at the center of the canvas.
- **Child Node**: A direct child of the current directory.
- **Back Control**: Inner control within the center node to navigate to the parent directory.

## 4. Functional Requirements
1. The system shall display the current directory as a center node.
2. The system shall render each child file or directory as a node connected to the center node by a straight line.
3. Clicking a directory node shall replace the center node with the clicked node and update child nodes to that directory’s children.
4. Clicking a file node shall open the file using the OS default handler or configured viewer.
5. The center node shall include an inner control that navigates to the parent directory.
6. Node sizes shall scale linearly between a minimum and maximum radius based on file/directory size, where max = 2 * min.
7. The radial distance of child nodes shall scale with the number of children to prevent overlap.
8. The system shall refresh its view when the underlying filesystem changes (file watcher).

## 5. Non-Functional Requirements
- Performance: Must remain responsive for directories with hundreds of children.
- Reliability: Navigation state shall not corrupt on filesystem changes.
- Portability: Core logic shall be OS-agnostic and reusable across platform shells.
- Accessibility: UI must provide keyboard navigation and screen reader metadata (platform-native).
- Security: Filesystem access must honor OS permissions and sandbox constraints.

## 6. Constraints
- Core engine implemented in Rust with a stable FFI boundary.
- Native UI shells per target OS (no embedded JS runtime for production OS integration).
- Layout must be deterministic for consistent navigation behavior.

## 7. Assumptions
- OS provides file metadata, open handlers, and file watcher APIs.
- UI shells can host a canvas-like rendering surface.

## 8. Out of Scope (Prototype Phase)
- Cross-device sync
- Collaborative navigation
- Advanced semantic tagging

## 9. Acceptance Criteria
- A user can traverse at least 3 directory levels without losing state.
- Node sizes visibly reflect relative file/directory sizes.
- No node overlap at typical directory sizes (<= 200 children).
