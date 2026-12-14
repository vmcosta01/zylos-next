# PACOTE: Metodo SDD: filosofia, templates, scripts, presets, workflows declarativos, design
# repo github/spec-kit @88a1d6c (MIT)

## Arquivos neste pacote
spec-driven.md
AGENTS.md
README.md
DEVELOPMENT.md
templates/checklist-template.md
templates/commands/analyze.md
templates/commands/checklist.md
templates/commands/clarify.md
templates/commands/constitution.md
templates/commands/converge.md
templates/commands/implement.md
templates/commands/plan.md
templates/commands/specify.md
templates/commands/tasks.md
templates/constitution-template.md
templates/plan-template.md
templates/spec-template.md
templates/tasks-template.md
templates/vscode-settings.json
workflows/assess/workflow.yml
workflows/bugfix/workflow.yml
workflows/speckit/workflow.yml
workflows/README.md
presets/README.md
presets/constitution-sync/README.md
presets/constitution-sync/commands/speckit.constitution.md
presets/lean/README.md
presets/lean/commands/speckit.constitution.md
presets/lean/commands/speckit.implement.md
presets/lean/commands/speckit.plan.md
presets/lean/commands/speckit.specify.md
presets/lean/commands/speckit.tasks.md
presets/scaffold/README.md
presets/scaffold/commands/speckit.myext.myextcmd.md
presets/scaffold/commands/speckit.specify.md
presets/scaffold/templates/myext-template.md
presets/scaffold/templates/spec-template.md
presets/self-test/commands/speckit.specify.md
presets/self-test/commands/speckit.wrap-test.md
presets/self-test/templates/checklist-template.md
presets/self-test/templates/constitution-template.md
presets/self-test/templates/plan-template.md
presets/self-test/templates/spec-template.md
presets/self-test/templates/tasks-template.md
presets/constitution-sync/preset.yml
presets/lean/preset.yml
presets/scaffold/preset.yml
presets/self-test/preset.yml
design/catalogs.md
design/cli.md
design/extension.md
design/file-helper.md
design/integration.md
design/mcp.md
design/shared.md
design/workflow-step.md
scripts/python/check_prerequisites.py
scripts/python/common.py
scripts/python/create_new_feature.py
scripts/python/resolve_template.py
scripts/python/setup_plan.py
scripts/python/setup_tasks.py
scripts/bash/check-prerequisites.sh
scripts/bash/common.sh
scripts/bash/create-new-feature.sh
scripts/bash/resolve-template.sh
scripts/bash/setup-plan.sh
scripts/bash/setup-tasks.sh
extensions/git/README.md
extensions/git/commands/speckit.git.commit.md
extensions/git/commands/speckit.git.feature.md
extensions/git/commands/speckit.git.initialize.md
extensions/git/commands/speckit.git.remote.md
extensions/git/commands/speckit.git.validate.md
extensions/git/config-template.yml
extensions/git/extension.yml
extensions/git/git-config.yml

## Cortados por tamanho: scripts/bash/check-prerequisites.sh, scripts/bash/common.sh, scripts/bash/create-new-feature.sh, scripts/bash/setup-tasks.sh, extensions/git/README.md, extensions/git/commands/speckit.git.commit.md, extensions/git/commands/speckit.git.feature.md, extensions/git/commands/speckit.git.remote.md, extensions/git/commands/speckit.git.validate.md, extensions/git/config-template.yml, extensions/git/extension.yml, extensions/git/git-config.yml

===== ARQUIVO: spec-driven.md =====
# Specification-Driven Development (SDD)

## The Power Inversion

For decades, code has been king. Specifications served code—they were the scaffolding we built and then discarded once the "real work" of coding began. We wrote PRDs to guide development, created design docs to inform implementation, drew diagrams to visualize architecture. But these were always subordinate to the code itself. Code was truth. Everything else was, at best, good intentions. Code was the source of truth, and as it moved forward, specs rarely kept pace. As the asset (code) and the implementation are one, it's not easy to have a parallel implementation without trying to build from the code.

Spec-Driven Development (SDD) inverts this power structure. Specifications don't serve code—code serves specifications. The Product Requirements Document (PRD) isn't a guide for implementation; it's the source that generates implementation. Technical plans aren't documents that inform coding; they're precise definitions that produce code. This isn't an incremental improvement to how we build software. It's a fundamental rethinking of what drives development.

The gap between specification and implementation has plagued software development since its inception. We've tried to bridge it with better documentation, more detailed requirements, stricter processes. These approaches fail because they accept the gap as inevitable. They try to narrow it but never eliminate it. SDD eliminates the gap by making specifications and their concrete implementation plans born from the specification executable. When specifications and implementation plans generate code, there is no gap—only transformation.

This transformation is now possible because AI can understand and implement complex specifications, and create detailed implementation plans. But raw AI generation without structure produces chaos. SDD provides that structure through specifications and subsequent implementation plans that are precise, complete, and unambiguous enough to generate working systems. The specification becomes the primary artifact. Code becomes its expression (as an implementation from the implementation plan) in a particular language and framework.

In this new world, maintaining software means evolving specifications. The intent of the development team is expressed in natural language ("**intent-driven development**"), design assets, core principles and other guidelines. The **lingua franca** of development moves to a higher level, and code is the last-mile approach.

Debugging means fixing specifications and their implementation plans that generate incorrect code. Refactoring means restructuring for clarity. The entire development workflow reorganizes around specifications as the central source of truth, with implementation plans and code as the continuously regenerated output. Updating apps with new features or creating a new parallel implementation because we are creative beings, means revisiting the specification and creating new implementation plans. This process is therefore a 0 -> 1, (1', ..), 2, 3, N.

The development team focuses in on their creativity, experimentation, their critical thinking.

## The SDD Workflow in Practice

The workflow begins with an idea—often vague and incomplete. Through iterative dialogue with AI, this idea becomes a comprehensive PRD. The AI asks clarifying questions, identifies edge cases, and helps define precise acceptance criteria. What might take days of meetings and documentation in traditional development happens in hours of focused specification work. This transforms the traditional SDLC—requirements and design become continuous activities rather than discrete phases. This is supportive of a **team process**, where team-reviewed specifications are expressed and versioned, created in branches, and merged.

When a product manager updates acceptance criteria, implementation plans automatically flag affected technical decisions. When an architect discovers a better pattern, the PRD updates to reflect new possibilities.

Throughout this specification process, research agents gather critical context. They investigate library compatibility, performance benchmarks, and security implications. Organizational constraints are discovered and applied automatically—your company's database standards, authentication requirements, and deployment policies seamlessly integrate into every specification.

From the PRD, AI generates implementation plans that map requirements to technical decisions. Every technology choice has documented rationale. Every architectural decision traces back to specific requirements. Throughout this process, consistency validation continuously improves quality. AI analyzes specifications for ambiguity, contradictions, and gaps—not as a one-time gate, but as an ongoing refinement.

Code generation begins as soon as specifications and their implementation plans are stable enough, but they do not have to be "complete." Early generations might be exploratory—testing whether the specification makes sense in practice. Domain concepts become data models. User stories become API endpoints. Acceptance scenarios become tests. This merges development and testing through specification—test scenarios aren't written after code, they're part of the specification that generates both implementation and tests.

The feedback loop extends beyond initial development. Production metrics and incidents don't just trigger hotfixes—they update specifications for the next regeneration. Performance bottlenecks become new non-functional requirements. Security vulnerabilities become constraints that affect all future generations. This iterative dance between specification, implementation, and operational reality is where true understanding emerges and where the traditional SDLC transforms into a continuous evolution.

## Why SDD Matters Now

Three trends make SDD not just possible but necessary:

First, AI capabilities have reached a threshold where natural language specifications can reliably generate working code. This isn't about replacing developers—it's about amplifying their effectiveness by automating the mechanical translation from specification to implementation. It can amplify exploration and creativity, support "start-over" easily, and support addition, subtraction, and critical thinking.

Second, software complexity continues to grow exponentially. Modern systems integrate dozens of services, frameworks, and dependencies. Keeping all these pieces aligned with original intent through manual processes becomes increasingly difficult. SDD provides systematic alignment through specification-driven generation. Frameworks may evolve to provide AI-first support, not human-first support, or architect around reusable components.

Third, the pace of change accelerates. Requirements change far more rapidly today than ever before. Pivoting is no longer exceptional—it's expected. Modern product development demands rapid iteration based on user feedback, market conditions, and competitive pressures. Traditional development treats these changes as disruptions. Each pivot requires manually propagating changes through documentation, design, and code. The result is either slow, careful updates that limit velocity, or fast, reckless changes that accumulate technical debt.

SDD can support what-if/simulation experiments: "If we need to re-implement or change the application to promote a business need to sell more T-shirts, how would we implement and experiment for that?"

SDD transforms requirement changes from obstacles into normal workflow. When specifications drive implementation, pivots become systematic regenerations rather than manual rewrites. Change a core requirement in the PRD, and affected implementation plans update automatically. Modify a user story, and corresponding API endpoints regenerate. This isn't just about initial development—it's about maintaining engineering velocity through inevitable changes.

## Core Principles

**Specifications as the Lingua Franca**: The specification becomes the primary artifact. Code becomes its expression in a particular language and framework. Maintaining software means evolving specifications.

**Executable Specifications**: Specifications must be precise, complete, and unambiguous enough to generate working systems. This eliminates the gap between intent and implementation.

**Continuous Refinement**: Consistency validation happens continuously, not as a one-time gate. AI analyzes specifications for ambiguity, contradictions, and gaps as an ongoing process.

**Research-Driven Context**: Research agents gather critical context throughout the specification process, investigating technical options, performance implications, and organizational constraints.

**Bidirectional Feedback**: Production reality informs specification evolution. Metrics, incidents, and operational learnings become inputs for specification refinement.

**Branching for Exploration**: Generate multiple implementation approaches from the same specification to explore different optimization targets—performance, maintainability, user experience, cost.

## Implementation Approaches

Today, practicing SDD requires assembling existing tools and maintaining discipline throughout the process. The methodology can be practiced with:

- AI assistants for iterative specification development
- Research agents for gathering technical context
- Code generation tools for translating specifications to implementation
- Version control systems adapted for specification-first workflows
- Consistency checking through AI analysis of specification documents

The key is treating specifications as the source of truth, with code as the generated output that serves the specification rather than the other way around.

## Streamlining SDD with Commands

The SDD methodology is significantly enhanced through three powerful commands that automate the specification → planning → tasking workflow:

### The `/speckit.specify` Command

This command transforms a simple feature description (the user-prompt) into a complete, structured specification with automatic repository management:

1. **Automatic Feature Numbering**: Scans existing specs to determine the next feature number (e.g., 001, 002, 003, …, 1000 — expands beyond 3 digits automatically)
2. **Branch Creation**: Generates a semantic branch name from your description and creates it automatically
3. **Template-Based Generation**: Copies and customizes the feature specification template with your requirements
4. **Directory Structure**: Creates the proper `specs/[branch-name]/` structure for all related documents

### The `/speckit.plan` Command

Once a feature specification exists, this command creates a comprehensive implementation plan:

1. **Specification Analysis**: Reads and understands the feature requirements, user stories, and acceptance criteria
2. **Constitutional Compliance**: Ensures alignment with project constitution and architectural principles
3. **Technical Translation**: Converts business requirements into technical architecture and implementation details
4. **Detailed Documentation**: Generates supporting documents for data models, API contracts, and test scenarios
5. **Quickstart Validation**: Produces a quickstart guide capturing key validation scenarios

### The `/speckit.tasks` Command

After a plan is created, this command analyzes the plan and related design documents to generate an executable task list:

1. **Inputs**: Reads `plan.md` (required) and, if present, `data-model.md`, `contracts/`, and `research.md`
2. **Task Derivation**: Converts contracts, entities, and scenarios into specific tasks
3. **Parallelization**: Marks independent tasks `[P]` and outlines safe parallel groups
4. **Output**: Writes `tasks.md` in the feature directory, ready for execution by a Task agent

### Example: Building a Chat Feature

Here's how these commands transform the traditional development workflow:

**Traditional Approach:**

```text
1. Write a PRD in a document (2-3 hours)
2. Create design documents (2-3 hours)
3. Set up project structure manually (30 minutes)
4. Write technical specifications (3-4 hours)
5. Create test plans (2 hours)
Total: ~12 hours of documentation work
```

**SDD with Commands Approach:**

```bash
# Step 1: Create the feature specification (5 minutes)
/speckit.specify Real-time chat system with message history and user presence

# This automatically:
# - Creates branch "003-chat-system"
# - Generates specs/003-chat-system/spec.md
# - Populates it with structured requirements

# Step 2: Generate implementation plan (5 minutes)
/speckit.plan WebSocket for real-time messaging, PostgreSQL for history, Redis for presence

# Step 3: Generate executable tasks (5 minutes)
/speckit.tasks

# This automatically creates:
# - specs/003-chat-system/plan.md
# - specs/003-chat-system/research.md (WebSocket library comparisons)
# - specs/003-chat-system/data-model.md (Message and User schemas)
# - specs/003-chat-system/contracts/ (WebSocket events, REST endpoints)
# - specs/003-chat-system/quickstart.md (Key validation scenarios)
# - specs/003-chat-system/tasks.md (Task list derived from the plan)
```

In 15 minutes, you have:

- A complete feature specification with user stories and acceptance criteria
- A detailed implementation plan with technology choices and rationale
- API contracts and data models ready for code generation
- Comprehensive test scenarios for both automated and manual testing
- All documents properly versioned in a feature branch

### The Power of Structured Automation

These commands don't just save time—they enforce consistency and completeness:

1. **No Forgotten Details**: Templates ensure every aspect is considered, from non-functional requirements to error handling
2. **Traceable Decisions**: Every technical choice links back to specific requirements
3. **Living Documentation**: Specifications stay in sync with code because they generate it
4. **Rapid Iteration**: Change requirements and regenerate plans in minutes, not days

The commands embody SDD principles by treating specifications as executable artifacts rather than static documents. They transform the specification process from a necessary evil into the driving force of development.

### Template-Driven Quality: How Structure Constrains LLMs for Better Outcomes

The true power of these commands lies not just in automation, but in how the templates guide LLM behavior toward higher-quality specifications. The templates act as sophisticated prompts that constrain the LLM's output in productive ways:

#### 1. **Preventing Premature Implementation Details**

The feature specification template explicitly instructs:

```text
- ✅ Focus on WHAT users need and WHY
- ❌ Avoid HOW to implement (no tech stack, APIs, code structure)
```

This constraint forces the LLM to maintain proper abstraction levels. When an LLM might naturally jump to "implement using React with Redux," the template keeps it focused on "users need real-time updates of their data." This separation ensures specifications remain stable even as implementation technologies change.

#### 2. **Forcing Explicit Uncertainty Markers**

Both templates mandate the use of `[NEEDS CLARIFICATION]` markers:

```text
When creating this spec from a user prompt:
1. **Mark all ambiguities**: Use [NEEDS CLARIFICATION: specific question]
2. **Don't guess**: If the prompt doesn't specify something, mark it
```

This prevents the common LLM behavior of making plausible but potentially incorrect assumptions. Instead of guessing that a "login system" uses email/password authentication, the LLM must mark it as `[NEEDS CLARIFICATION: auth method not specified - email/password, SSO, OAuth?]`.

#### 3. **Structured Thinking Through Checklists**

The templates include comprehensive checklists that act as "unit tests" for the specification:

```markdown
### Requirement Completeness

- [ ] No [NEEDS CLARIFICATION] markers remain
- [ ] Requirements are testable and unambiguous
- [ ] Success criteria are measurable
```

These checklists force the LLM to self-review its output systematically, catching gaps that might otherwise slip through. It's like giving the LLM a quality assurance framework.

#### 4. **Constitutional Compliance Through Gates**

The implementation plan template enforces architectural principles through phase gates:

```markdown
### Phase -1: Pre-Implementation Gates

#### Simplicity Gate (Article VII)

- [ ] Using ≤3 projects?
- [ ] No future-proofing?

#### Anti-Abstraction Gate (Article VIII)

- [ ] Using framework directly?
- [ ] Single model representation?
```

These gates prevent over-engineering by making the LLM explicitly justify any complexity. If a gate fails, the LLM must document why in the "Complexity Tracking" section, creating accountability for architectural decisions.

#### 5. **Hierarchical Detail Management**

The templates enforce proper information architecture:

```text
**IMPORTANT**: This implementation plan should remain high-level and readable.
Any code samples, detailed algorithms, or extensive technical specifications
must be placed in the appropriate `implementation-details/` file
```

This prevents the common problem of specifications becoming unreadable code dumps. The LLM learns to maintain appropriate detail levels, extracting complexity to separate files while keeping the main document navigable.

#### 6. **Test-First Thinking**

The implementation template enforces test-first development:

```text
### File Creation Order
1. Create `contracts/` with API specifications
2. Create test files in order: contract → integration → e2e → unit
3. Create source files to make tests pass
```

This ordering constraint ensures the LLM thinks about testability and contracts before implementation, leading to more robust and verifiable specifications.

#### 7. **Preventing Speculative Features**

Templates explicitly discourage speculation:

```text
- [ ] No speculative or "might need" features
- [ ] All phases have clear prerequisites and deliverables
```

This stops the LLM from adding "nice to have" features that complicate implementation. Every feature must trace back to a concrete user story with clear acceptance criteria.

### The Compound Effect

These constraints work together to produce specifications that are:

- **Complete**: Checklists ensure nothing is forgotten
- **Unambiguous**: Forced clarification markers highlight uncertainties
- **Testable**: Test-first thinking baked into the process
- **Maintainable**: Proper abstraction levels and information hierarchy
- **Implementable**: Clear phases with concrete deliverables

The templates transform the LLM from a creative writer into a disciplined specification engineer, channeling its capabilities toward producing consistently high-quality, executable specifications that truly drive development.

## The Constitutional Foundation: Enforcing Architectural Discipline

At the heart of SDD lies a constitution—a set of immutable principles that govern how specifications become code. The constitution (`memory/constitution.md`) acts as the architectural DNA of the system, ensuring that every generated implementation maintains consistency, simplicity, and quality.

### The Nine Articles of Development

The constitution defines nine articles that shape every aspect of the development process:

#### Article I: Library-First Principle

Every feature must begin as a standalone library—no exceptions. This forces modular design from the start:

```text
Every feature in Specify MUST begin its existence as a standalone library.
No feature shall be implemented directly within application code without
first being abstracted into a reusable library component.
```

This principle ensures that specifications generate modular, reusable code rather than monolithic applications. When the LLM generates an implementation plan, it must structure features as libraries with clear boundaries and minimal dependencies.

#### Article II: CLI Interface Mandate

Every library must expose its functionality through a command-line interface:

```text
All CLI interfaces MUST:
- Accept text as input (via stdin, arguments, or files)
- Produce text as output (via stdout)
- Support JSON format for structured data exchange
```

This enforces observability and testability. The LLM cannot hide functionality inside opaque classes—everything must be accessible and verifiable through text-based interfaces.

#### Article III: Test-First Imperative

The most transformative article—no code before tests:

```text
This is NON-NEGOTIABLE: All implementation MUST follow strict Test-Driven Development.
No implementation code shall be written before:
1. Unit tests are written
2. Tests are validated and approved by the user
3. Tests are confirmed to FAIL (Red phase)
```

This completely inverts traditional AI code generation. Instead of generating code and hoping it works, the LLM must first generate comprehensive tests that define behavior, get them approved, and only then generate implementation.

#### Articles IV, V & VI: Project-Defined Governance

Articles IV, V, and VI are intentionally defined by each project's constitution rather than prescribed by Spec Kit. The constitution template provides placeholder slots and example concerns such as integration testing, observability, versioning, and breaking changes, but teams replace those placeholders with the principles that match their system and organization.

This keeps the nine-article structure stable while allowing each project to encode its own non-negotiable standards. For one project, Article IV might govern security and access boundaries; for another, it might define integration test requirements. The `/speckit.analyze` command evaluates the concrete constitution in the project, so these project-defined articles participate in compliance checks just like the built-in examples.

#### Articles VII & VIII: Simplicity and Anti-Abstraction

These paired articles combat over-engineering:

```text
Section 7.3: Minimal Project Structure
- Maximum 3 projects for initial implementation
- Additional projects require documented justification

Section 8.1: Framework Trust
- Use framework features directly rather than wrapping them
```

When an LLM might naturally create elaborate abstractions, these articles force it to justify every layer of complexity. The implementation plan template's "Phase -1 Gates" directly enforce these principles.

#### Article IX: Integration-First Testing

Prioritizes real-world testing over isolated unit tests:

```text
Tests MUST use realistic environments:
- Prefer real databases over mocks
- Use actual service instances over stubs
- Contract tests mandatory before implementation
```

This ensures generated code works in practice, not just in theory.

### Constitutional Enforcement Through Templates

The implementation plan template operationalizes these articles through concrete checkpoints:

```markdown
### Phase -1: Pre-Implementation Gates

#### Simplicity Gate (Article VII)

- [ ] Using ≤3 projects?
- [ ] No future-proofing?

#### Anti-Abstraction Gate (Article VIII)

- [ ] Using framework directly?
- [ ] Single model representation?

#### Integration-First Gate (Article IX)

- [ ] Contracts defined?
- [ ] Contract tests written?
```

These gates act as compile-time checks for architectural principles. The LLM cannot proceed without either passing the gates or documenting justified exceptions in the "Complexity Tracking" section.

### The Power of Immutable Principles

The constitution's power lies in its immutability. While implementation details can evolve, the core principles remain constant. This provides:

1. **Consistency Across Time**: Code generated today follows the same principles as code generated next year
2. **Consistency Across LLMs**: Different AI models produce architecturally compatible code
3. **Architectural Integrity**: Every feature reinforces rather than undermines the system design
4. **Quality Guarantees**: Test-first, library-first, and simplicity principles ensure maintainable code

### Constitutional Evolution

While principles are immutable, their application can evolve:

```text
Section 4.2: Amendment Process
Modifications to this constitution require:
- Explicit documentation of the rationale for change
- Review and approval by project maintainers
- Backwards compatibility assessment
```

This allows the methodology to learn and improve while maintaining stability. The constitution shows its own evolution with dated amendments, demonstrating how principles can be refined based on real-world experience.

### Beyond Rules: A Development Philosophy

The constitution isn't just a rulebook—it's a philosophy that shapes how LLMs think about code generation:

- **Observability Over Opacity**: Everything must be inspectable through CLI interfaces
- **Simplicity Over Cleverness**: Start simple, add complexity only when proven necessary
- **Integration Over Isolation**: Test in real environments, not artificial ones
- **Modularity Over Monoliths**: Every feature is a library with clear boundaries

By embedding these principles into the specification and planning process, SDD ensures that generated code isn't just functional—it's maintainable, testable, and architecturally sound. The constitution transforms AI from a code generator into an architectural partner that respects and reinforces system design principles.

## The Transformation

This isn't about replacing developers or automating creativity. It's about amplifying human capability by automating mechanical translation. It's about creating a tight feedback loop where specifications, research, and code evolve together, each iteration bringing deeper understanding and better alignment between intent and implementation.

Software development needs better tools for maintaining alignment between intent and implementation. SDD provides the methodology for achieving this alignment through executable specifications that generate code rather than merely guiding it.


===== ARQUIVO: AGENTS.md =====
# AGENTS.md

## About Spec Kit and Specify

**GitHub Spec Kit** is a comprehensive toolkit for implementing Spec-Driven Development (SDD) - a methodology that emphasizes creating clear specifications before implementation. The toolkit includes templates, scripts, and workflows that guide development teams through a structured approach to building software.

**Specify CLI** is the command-line interface that bootstraps projects with the Spec Kit framework. It sets up the necessary directory structures, templates, and AI agent integrations to support the Spec-Driven Development workflow.

The toolkit supports multiple AI coding assistants, allowing teams to use their preferred tools while maintaining consistent project structure and development practices.

## Adding or Updating CLI Commands

Before adding, updating, or reorganizing Specify CLI commands, read
[Shared Command Application Architecture](design/shared.md) and
[Specify CLI Command Architecture](design/cli.md). They define the shared
operation boundary, command-module naming, private phases, nested command
groups, registration ownership, and mirrored tests.

## Adding or Updating MCP Commands

Before adding or changing MCP tools for Specify commands, read
[Shared Command Application Architecture](design/shared.md) and
[Specify MCP Command Architecture](design/mcp.md). They define the shared
operation boundary, typed contracts, explicit inventory, side-effect metadata,
the local stdio protocol boundary, and mirrored tests.

## Adding or Updating Agent Integrations

Before adding or changing AI agent integrations, read
[Agent Integration Design](design/integration.md). It covers
delivery routes, output formats, registration, and install/uninstall ownership.

## Adding or Updating Workflow Steps

Before adding or changing workflow step types, read
[Workflow Step Design](design/workflow-step.md). It covers registration,
validation, execution, resume, and installed step packages.

## Project-Scoped Filesystem I/O

Before adding or changing filesystem reads or writes under a project root, read
[Scoped FileHelper and project policy](design/file-helper.md). It defines the
FileHelper policy, project-specific policy handoff, and symlink restrictions.
Policy preflight alone does not protect I/O performed later by other helpers.

## Testing Executable Behavior

Before changing code or configuration that runs or controls execution without
an LLM, read
[Testing deterministic behavior](CONTRIBUTING.md#testing-deterministic-behavior).
Behavioral changes need positive and negative coverage; bug fixes need
before-and-after regression evidence.

## PowerShell Compatibility

All PowerShell scripts in the repository and all generated PowerShell
functionality MUST support PowerShell 7 and later. Use syntax, cmdlets,
parameters, and .NET APIs available at that minimum. Preserve behavioral parity
with Bash and Python, and follow the
[contributor testing guidance](CONTRIBUTING.md#testing-deterministic-behavior)
for PowerShell validation evidence.

## Branches and Agent Contributions

When creating a branch, follow [Branch naming](CONTRIBUTING.md#branch-naming).
Before authoring commits, opening PRs, or posting review comments, read
[Agent-authored Git and review activity](CONTRIBUTING.md#agent-authored-git-and-review-activity).
Agent-authored commits and AI-generated PRs and comments each require their
own disclosure; a PR-body disclosure alone does not cover later activity.

## Other Contribution Guidance

For contribution or repository-workflow questions not covered above, or when
the applicable guidance is unclear, read [CONTRIBUTING.md](CONTRIBUTING.md)
before acting.

## Common Pitfalls

- **Running tests against the wrong environment:** Run the suite inside this
  worktree's own virtualenv (`uv sync --extra test` then
  `.venv/bin/python -m pytest`). A bare `uv run pytest` can pick up an
  editable install from another worktree and fail to import new subpackages.


===== ARQUIVO: README.md =====
<div align="center">
    <img src="https://raw.githubusercontent.com/github/spec-kit/main/media/logo_large.webp" alt="Spec Kit Logo" width="200" height="200"/>
    <h1>🌱 Spec Kit</h1>
    <h3><em>Build with a spec, fix a bug, or assess an idea — with your coding agent.</em></h3>
</div>

<p align="center">
    <a href="https://github.com/github/spec-kit/releases/latest"><img src="https://img.shields.io/github/v/release/github/spec-kit" alt="Latest Release"/></a>
    <a href="https://github.com/github/spec-kit/stargazers"><img src="https://img.shields.io/github/stars/github/spec-kit?style=social" alt="GitHub stars"/></a>
    <a href="https://github.com/github/spec-kit/blob/main/LICENSE"><img src="https://img.shields.io/github/license/github/spec-kit" alt="License"/></a>
    <a href="https://github.github.io/spec-kit/"><img src="https://img.shields.io/badge/docs-GitHub_Pages-blue" alt="Documentation"/></a>
</p>

<p align="center">
    <strong>English</strong> ·
    <a href="./README.zh-CN.md">简体中文</a> ·
    <a href="./README.ja.md">日本語</a> ·
    <a href="./README.ko.md">한국어</a>
</p>

Spec Kit is an open source toolkit that gives AI coding agents structured
processes, reusable templates, and documented outcomes. Start with a ready-made
process, customize it, or bring your own.

## Choose your process

| What you need | Process | Outcome |
| --- | --- | --- |
| Build a feature or application | [Spec-Driven Development](#spec-driven-development) | A specification carried through planning, implementation, and convergence |
| Diagnose and repair broken behavior | [Bug fixing](#bug-fixing) | An assessed cause, scoped fix, and recorded verification |
| Decide whether an idea deserves investment | [Idea assessment](#idea-assessment) | An evidence-backed go, clarify, or stop decision |
| Adopt or create a different process | [Your own process](#capabilities) | A process adapted or assembled from reusable primitives |

These are independent entry points, not mandatory phases. SDD ships in core;
bug fixing and assessment are bundled extensions you install when needed, and
the primitives below let you adopt or create other processes.

## Capabilities

Spec Kit combines ready-to-use processes with composable mechanisms:

| Capability | Spec Kit mechanism |
| --- | --- |
| Connect to or switch between coding agents | [Integration](https://github.github.io/spec-kit/integrations/index.html) |
| Add a command, quality gate, or complete process | [Extension](https://github.github.io/spec-kit/extensions/overview.html) |
| Connect a process to an external tool or service | [Extension](https://github.github.io/spec-kit/extensions/overview.html) |
| React to coding-agent lifecycle events | [Extension runtime event](https://github.github.io/spec-kit/extensions/api.html#extension-runtime-events) |
| Run extension commands before or after Spec Kit commands | [Extension hook](https://github.github.io/spec-kit/extensions/api.html#hook-configuration) |
| Adapt templates, commands, terminology, or methodology | [Preset](https://github.github.io/spec-kit/presets/overview.html) |
| Enforce organizational or regulatory standards | [Preset](https://github.github.io/spec-kit/presets/overview.html) |
| Override a template for one project | [Project-local override](https://github.github.io/spec-kit/how-to/customization.html#project-local-overrides-and-resolution) |
| Automate prompts, commands, gates, and shell tasks | [Workflow](https://github.github.io/spec-kit/workflows/overview.html) |
| Modify an installed workflow without forking it | [Workflow overlay](https://github.github.io/spec-kit/workflows/overlays.html) |
| Add reusable executable behavior to workflows | [Workflow step](https://github.github.io/spec-kit/workflow-steps/developing.html#custom-step-packages) |
| Install a curated setup for a role or team | [Bundle](https://github.github.io/spec-kit/bundles/overview.html) |
| Discover community components | [Catalog](https://github.github.io/spec-kit/overview/catalogs.html) |
| Host a private catalog of approved components | [Catalog](https://github.github.io/spec-kit/overview/catalogs.html) |
| Access private catalogs and component downloads | [Authentication](https://github.github.io/spec-kit/reference/authentication.html) |
| Work offline or behind a firewall | [Local sources and self-hosted catalogs](https://github.github.io/spec-kit/install/air-gapped.html) |
| Inspect which layer supplies a command, template, or script | [Artifact inventory](https://github.github.io/spec-kit/overview/artifacts.html) |

Search the active catalogs with commands such as `specify extension search`,
`specify preset search`, `specify workflow search`, and `specify bundle search`.
Spec Kit includes community catalogs, and organizations can add their own
curated sources. Catalog listings are not audits or endorsements, so review
community source code before installing or running it.

<a id="-get-started"></a>
<a id="-prerequisites"></a>

## Get started

You need Python 3.11+, [uv](https://github.github.io/spec-kit/install/uv.html),
and a supported AI coding agent on Linux, macOS, or Windows.
The PowerShell scripts, the default on Windows, require
[PowerShell 7+](https://github.github.io/spec-kit/installation.html#installing-powershell-7-or-later).

Run these commands in your terminal to install Spec Kit and create a project.
This example uses GitHub Copilot.

```bash
uv tool install specify-cli
specify init my-project --integration copilot
cd my-project
```

<a id="-supported-ai-coding-agent-integrations"></a>

After installing the Specify CLI and creating your project, launch your coding
agent in the project directory, then choose a process below.

For other setups:

- [Installation](https://github.github.io/spec-kit/installation.html) for pinned releases, other installers, CI, and troubleshooting.
- [Existing projects](https://github.github.io/spec-kit/how-to/existing-projects.html) to start with code you already have.
- [Other agents](https://github.github.io/spec-kit/integrations/index.html) for integration keys and [invocation syntax](https://github.github.io/spec-kit/integrations/cli.html#command-invocation).
- [Upgrade](https://github.github.io/spec-kit/upgrade.html) to update an existing installation.

<a id="-what-is-spec-driven-development"></a>
<a id="sdd-quickstart"></a>

## Spec-Driven Development

Define what to build and why, then turn the specification into a plan, tasks,
and working code.

The minimal flow is shown below. Create a constitution once per project and
repeat the remaining steps for each feature. Run these skills in your agent's
chat, not your terminal, one at a time, reviewing each result before continuing.

This example uses GitHub Copilot's default skills syntax. For another agent,
use its [equivalent invocation syntax](https://github.github.io/spec-kit/integrations/cli.html#command-invocation).

```text
/speckit-constitution Create principles focused on code quality, testing, and maintainability.
/speckit-specify Build a photo organizer with albums grouped by date and a tile preview of each album.
/speckit-plan Use Vite with vanilla JavaScript. Keep images local and store metadata in SQLite.
/speckit-tasks
/speckit-implement
/speckit-converge
```

Repeat implement and converge until convergence reports `Converged`.
For clarification, checklists, and consistency analysis, see the SDD walkthrough.

[SDD walkthrough](https://github.github.io/spec-kit/quickstart.html) ·
[Command reference](https://github.github.io/spec-kit/reference/agentic-sdd.html)

<a id="-bug-fixing-with-spec-kit"></a>
<a id="bug-fix-quickstart"></a>

## Bug fixing

Assess the cause, fix the bug, and verify the original symptom is resolved.
No SDD feature workflow is required first.

Install the bug-fixing extension in your terminal, from the project directory:

```bash
specify extension add bug
```

Run these skills in your agent's chat, not your terminal, one at a time,
reviewing each result before continuing.

This example uses GitHub Copilot's default skills syntax. For another agent,
use its [equivalent invocation syntax](https://github.github.io/spec-kit/integrations/cli.html#command-invocation).

```text
/speckit-bug-assess "Submitting an empty password crashes the login form." slug=login-crash
/speckit-bug-fix slug=login-crash
/speckit-bug-test slug=login-crash
```

Review the reports in `.specify/bugs/login-crash/`. The final verdict is
`verified`, `partial`, or `failed`; only `verified` confirms a successful fix.

[Bug-fixing walkthrough](https://github.github.io/spec-kit/guides/bugfix.html) ·
[Command reference](https://github.github.io/spec-kit/reference/agentic-bugfix.html)

<a id="-assessing-ideas-with-spec-kit"></a>
<a id="idea-assessment-quickstart"></a>

## Idea assessment

Gather evidence to decide whether an idea is worth pursuing.
No source code or SDD feature workflow is required.

Install the assessment extension in your terminal, from the project directory:

```bash
specify extension add assess
```

Run these skills in your agent's chat, not your terminal, one at a time,
reviewing each result before continuing.

This example uses GitHub Copilot's default skills syntax. For another agent,
use its [equivalent invocation syntax](https://github.github.io/spec-kit/integrations/cli.html#command-invocation).

```text
/speckit-assess-intake "Let users work offline and sync when they reconnect." slug=offline-mode
/speckit-assess-research slug=offline-mode
/speckit-assess-define slug=offline-mode
/speckit-assess-shape slug=offline-mode
/speckit-assess-decide slug=offline-mode
```

Review the artifacts in `.specify/assessments/offline-mode/` and the final
decision: `go`, `needs-clarification`, or `kill`. Resolve unknowns by editing the
existing Markdown artifacts, directly or with your agent, rather than rerunning
whole stages. If you choose to build a software idea with a `go` decision,
establish a project constitution if needed, then pass the handoff summary from
`decision.md` to `/speckit-specify`. Stopping with a documented reason is also a
useful outcome.

[Assessment walkthrough](https://github.github.io/spec-kit/guides/assessment.html) ·
[Command reference](https://github.github.io/spec-kit/reference/agentic-assessment.html)

<a id="-making-spec-kit-your-own-extensions--presets"></a>
<a id="-bundles-role-based-setups"></a>
<a id="-community"></a>

## Customize or bring your own process

Customize Spec-Driven Development, bug fixing, or idea assessment to fit your
team's standards. Or bring your own process without adopting any of them.
Combine the [capabilities above](#capabilities) to match your goal:

- Adapt an existing process with a preset, such as requiring regulatory traceability in plans. Use a project-local override for a one-off template change.
- Bring your own process by adding its commands through an extension and exposing them to your coding agent through an integration.
- Automate commands and checks in a workflow. Use overlays to adapt an installed workflow without forking it, or add custom workflow steps when the built-in types are not enough.
- Share a reusable setup by packaging its extensions, presets, workflows, and workflow steps in a bundle.

Start with the smallest change that meets your needs; you do not have to replace
the whole process.

[Customization guide](https://github.github.io/spec-kit/how-to/customization.html) ·
[Community components and walkthroughs](https://github.github.io/spec-kit/community/overview.html)

<a id="-specify-cli-reference"></a>
<a id="available-slash-commands"></a>
<a id="-learn-more"></a>
<a id="-core-philosophy"></a>
<a id="-development-phases"></a>
<a id="-experimental-goals"></a>
<a id="-does-spec-kit-use-spec-kit"></a>

## Documentation

- [CLI reference](https://github.github.io/spec-kit/index.html#specify-cli) and [process commands](https://github.github.io/spec-kit/reference/agentic-sdd.html#command-overview)
- [How-to guides](https://github.github.io/spec-kit/how-to/index.html) for applying Spec Kit to your project work
- [SDD philosophy](https://github.github.io/spec-kit/how-to/sdd.html), [full methodology](./spec-driven.md), and [evolving existing specs](https://github.github.io/spec-kit/how-to/evolving-specs.html)
- [Project history](https://github.github.io/spec-kit/overview/history.html)
- [How Spec Kit uses Spec Kit](./CONTRIBUTING.md#does-spec-kit-use-spec-kit)

## In the news

- [From User Story to Pull Request: Harness Engineering with GitHub Copilot](https://medium.com/@dkarthik2912/from-user-story-to-pull-request-harness-engineering-with-github-copilot-2a6cd8c51529) (November 30, 2026) — Dinesh Kumar shows how Spec Kit artifacts support a Copilot engineering workflow.
- [How to set up GitHub Spec Kit (Windows, macOS and Linux)](https://www.pluginstackai.com/guides/spec-kit-setup/) (November 27, 2026) — PluginStack walks through installation and setup across supported platforms.
- [Getting Started with GitHub Spec Kit](https://www.tvaidyan.com/2026/11/25/getting-started-with-github-spec-kit/) (November 25, 2026) — Tom Vaidyan walks through an orders CSV export using Spec Kit.
- [Build Flappy Ghost with Spec Kit, GitHub Copilot and Test-Driven Development](https://cloud-authority.com/build-flappy-ghost-with-spec-kit-github-copilot-and-test-driven-development) (November 20, 2026) — Siddhesh Prabhugaonkar builds a browser game using Spec Kit and test-driven development.
- [Spec Kit now stamps a version on every skill it generates. Here's why that matters](https://dev.to/louis_esterhuizen_8aa8bb8/spec-kit-now-stamps-a-version-on-every-skill-it-generates-heres-why-that-matters-25oe) (November 17, 2026) — Louis Esterhuizen explains the addition of version provenance to generated skills.

## Star history

<p align="center">
    <a href="https://www.star-history.com/#github/spec-kit&Date">
        <picture>
            <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=github%2Fspec-kit&type=Date&theme=dark"/>
            <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=github%2Fspec-kit&type=Date"/>
            <img src="https://api.star-history.com/svg?repos=github%2Fspec-kit&type=Date" alt="Spec Kit star history chart"/>
        </picture>
    </a>
</p>

<p align="center">
    <em>Thanks to everyone who helps Spec Kit shine.</em>
</p>

<a id="-support"></a>

## Support and contributing

[Report a bug or request a feature](https://github.com/github/spec-kit/issues/new) ·
[Contributing guide](./CONTRIBUTING.md) · [Code of conduct](./CODE_OF_CONDUCT.md)

<a id="-license"></a>

Spec Kit is [MIT licensed](./LICENSE).


===== ARQUIVO: DEVELOPMENT.md =====
# Development Notes

Spec Kit is a toolkit for spec-driven development. At its core, it is a coordinated set of prompts, templates, scripts, and CLI/integration assets that define and deliver a spec-driven workflow for AI coding agents. This document is a starting point for people modifying Spec Kit itself, with a compact orientation to the key project documents and repository organization.

**Essential project documents:**

| Document                                                   | Role                                                                                  |
| ---------------------------------------------------------- | ------------------------------------------------------------------------------------- |
| [README.md](README.md)                                     | Primary user-facing overview of Spec Kit and its workflow.                            |
| [DEVELOPMENT.md](DEVELOPMENT.md)                           | This document.                                                                        |
| [spec-driven.md](spec-driven.md)                           | End-to-end explanation of the Spec-Driven Development workflow supported by Spec Kit. |
| [RELEASE-PROCESS.md](.github/workflows/RELEASE-PROCESS.md) | Release workflow, versioning rules, and changelog generation process.                 |
| [docs/index.md](docs/index.md)                             | Entry point to the `docs/` documentation set.                                         |
| [CONTRIBUTING.md](CONTRIBUTING.md)                         | Contribution process, review expectations, testing, and required development practices. |

**Main repository components:**

| Directory          | Role                                                                                        |
| ------------------ | ------------------------------------------------------------------------------------------- |
| `templates/`       | Prompt assets and templates that define the core workflow behavior and generated artifacts. |
| `scripts/`         | Supporting scripts used by the workflow, setup, and repository tooling.                     |
| `src/specify_cli/` | Python source for the `specify` CLI, including agent-specific assets.                       |
| `extensions/`      | Extension-related docs, catalogs, and supporting assets.                                    |
| `presets/`         | Preset-related docs, catalogs, and supporting assets.                                       |


===== ARQUIVO: templates/checklist-template.md =====
# [CHECKLIST TYPE] Checklist: [FEATURE NAME]

**Purpose**: [Brief description of what this checklist covers]
**Created**: [DATE]
**Feature**: [Link to spec.md or relevant documentation]

**Note**: This custom checklist is generated by the `__SPECKIT_COMMAND_CHECKLIST__` command based on feature context and requirements.
**Review Ownership**: This checklist is a reviewer-owned requirements-quality review artifact. Mark an item `[x]` only when the reviewer determines the requirements-quality criterion is satisfied.
**Marker Semantics**: `[x]` means the criterion has been reviewed and satisfied for requirements quality. It does not mean implementation work is complete.

<!--
  ============================================================================
  IMPORTANT: The checklist items below are SAMPLE ITEMS for illustration only.

  The __SPECKIT_COMMAND_CHECKLIST__ command MUST replace these with actual items based on:
  - User's specific checklist request
  - Feature requirements from spec.md
  - Technical context from plan.md
  - Implementation details from tasks.md

  DO NOT keep these sample items in the generated checklist file.
  ============================================================================
-->

## [Category 1]

- [ ] CHK001 First checklist item with clear action
- [ ] CHK002 Second checklist item
- [ ] CHK003 Third checklist item

## [Category 2]

- [ ] CHK004 Another category item
- [ ] CHK005 Item with specific criteria
- [ ] CHK006 Final item in this category

## Notes

- Mark items `[x]` only after review confirms the requirement-quality criterion is satisfied
- Leave items unchecked when they still require clarification, correction, or reviewer evaluation
- `__SPECKIT_COMMAND_IMPLEMENT__` reads checklist checkbox state as a gate and must not modify markers
- `checklists/requirements.md` has a separate built-in lifecycle maintained by `__SPECKIT_COMMAND_SPECIFY__` and `__SPECKIT_COMMAND_CLARIFY__`
- Add comments or findings inline
- Link to relevant resources or documentation
- Items are numbered sequentially for easy reference


===== ARQUIVO: templates/commands/analyze.md =====
---
description: Perform a non-destructive cross-artifact consistency and quality analysis across spec.md, plan.md, and tasks.md after task generation.
scripts:
  sh: scripts/bash/check-prerequisites.sh --json --require-spec --require-tasks --include-tasks
  ps: scripts/powershell/check-prerequisites.ps1 -Json -RequireSpec -RequireTasks -IncludeTasks
  py: scripts/python/check_prerequisites.py --json --require-spec --require-tasks --include-tasks
---

## User Input

```text
$ARGUMENTS
```

You **MUST** consider the user input before proceeding (if not empty).

## Pre-Execution Checks

**Check for extension hooks (before analysis)**:
- Check if `.specify/extensions.yml` exists in the project root.
- If it exists, read it and look for entries under the `hooks.before_analyze` key
- If the YAML cannot be parsed or is invalid, do not skip silently: tell the user that `.specify/extensions.yml` could not be read (include the parser error) and that no hooks were checked, including any mandatory (`optional: false`) hooks registered there, then continue normally
- Filter out hooks where `enabled` is explicitly `false`. Treat hooks without an `enabled` field as enabled by default.
- For each remaining hook, do **not** attempt to interpret or evaluate hook `condition` expressions:
  - If the hook has no `condition` field, or it is null/empty, treat the hook as executable
  - If the hook defines a non-empty `condition`, skip the hook and leave condition evaluation to the HookExecutor implementation
- For each executable hook, output the following based on its `optional` flag:
  - **Optional hook** (`optional: true`):
    ```
    ## Extension Hooks

    **Optional Pre-Hook**: {extension}
    Command: `/{command}`
    Description: {description}

    Prompt: {prompt}
    To execute: `/{command}`
    ```
  - **Mandatory hook** (`optional: false`):
    ```
    ## Extension Hooks

    **Automatic Pre-Hook**: {extension}
    Executing: `/{command}`
    EXECUTE_COMMAND: {command}

    Wait for the result of the hook command before proceeding to the Goal.
    ```
    After emitting the block above you MUST actually invoke the hook and wait for it to finish before continuing. Run it the same way you would run the command yourself in this agent/session (the invocation may differ from the literal `{command}` id shown above, e.g. a skills-mode agent runs it as `/skill:speckit-...` or `$speckit-...`). Emitting the block alone does not run the hook.
- If no hooks are registered or `.specify/extensions.yml` does not exist, skip silently

## Goal

Identify inconsistencies, duplications, ambiguities, and underspecified items across the three core artifacts (`spec.md`, `plan.md`, `tasks.md`) before implementation. When `data-model.md` exists, also check constrained-field task citations and constraint consistency against it. This command MUST run only after `__SPECKIT_COMMAND_TASKS__` has successfully produced a complete `tasks.md`.

## Operating Constraints

**STRICTLY READ-ONLY**: Do **not** modify any files. Output a structured analysis report. Offer an optional remediation plan (user must explicitly approve before any follow-up editing commands would be invoked manually).

**Constitution Authority**: The project constitution (`/memory/constitution.md`) is **non-negotiable** within this analysis scope. Constitution conflicts are automatically CRITICAL and require adjustment of the spec, plan, or tasks—not dilution, reinterpretation, or silent ignoring of the principle. If a principle itself needs to change, that must occur in a separate, explicit constitution update outside `__SPECKIT_COMMAND_ANALYZE__`.

## Execution Steps

### 1. Initialize Analysis Context

Run `{SCRIPT}` once from repo root and parse JSON for FEATURE_DIR and AVAILABLE_DOCS. Derive absolute paths:

- SPEC = FEATURE_DIR/spec.md
- PLAN = FEATURE_DIR/plan.md
- TASKS = FEATURE_DIR/tasks.md
- DATA_MODEL = FEATURE_DIR/data-model.md (optional)

Abort with an error message if any required file is missing (instruct the user to run missing prerequisite command).
For single quotes in args like "I'm Groot", use escape syntax: e.g 'I'\''m Groot' (or double-quote if possible: "I'm Groot").

### 2. Load Artifacts (Progressive Disclosure)

Load only the minimal necessary context from each artifact:

**From spec.md:**

- Overview/Context
- Functional Requirements
- Success Criteria (measurable outcomes — e.g., performance, security, availability, user success, business impact)
- User Stories
- Edge Cases (if present)

**From plan.md:**

- Architecture/stack choices
- Data Model references
- Phases
- Technical constraints

**From tasks.md:**

- Task IDs
- Descriptions
- Phase grouping
- Parallel markers [P]
- Referenced file paths

**From data-model.md (if present):**

- Entity and exact field names, canonical source locations, and explicit constraints (max/min length, nullable/required, enum values, validation rules), including constraints encoded in field types
- If absent or no constrained fields exist, constrained-field checks are not applicable; do not invent fields or constraints or fail analysis for the missing optional document

**From constitution:**

- Load `/memory/constitution.md` for principle validation

### 3. Build Semantic Models

Create internal representations (do not include raw artifacts in output):

- **Requirements inventory**: For each Functional Requirement (FR-###) and Success Criterion (SC-###), record a stable key. Use the explicit FR-/SC- identifier as the primary key when present, and optionally also derive an imperative-phrase slug for readability (e.g., "User can upload file" → `user-can-upload-file`). Include only Success Criteria items that require buildable work (e.g., load-testing infrastructure, security audit tooling), and exclude post-launch outcome metrics and business KPIs (e.g., "Reduce support tickets by 50%").
- **User story/action inventory**: Discrete user actions with acceptance criteria
- **Task coverage mapping**: Map each task to one or more requirements or stories (inference by keyword / explicit reference patterns like IDs or key phrases)
- **Constrained-field inventory** (when applicable): Record each canonical `Entity.field`, its constraints, and its location in data-model.md; keep identically named fields on different entities distinct
- **Field citation mapping** (when applicable): Map explicit data-model.md references with exact `Entity.field` identities to implementing task IDs and task locations; retain unresolved references and task-stated constraints for the detection passes
- **Constitution rule set**: Extract principle names and MUST/SHOULD normative statements

### 4. Detection Passes (Token-Efficient Analysis)

Focus on high-signal findings. Limit to 50 findings total; aggregate remainder in overflow summary.

#### A. Duplication Detection

- Identify near-duplicate requirements
- Mark lower-quality phrasing for consolidation

#### B. Ambiguity Detection

- Flag vague adjectives (fast, scalable, secure, intuitive, robust) lacking measurable criteria
- Flag unresolved placeholders (TODO, TKTK, ???, `<placeholder>`, etc.)

#### C. Underspecification

- Requirements with verbs but missing object or measurable outcome
- User stories missing acceptance criteria alignment
- Tasks referencing files or components not defined in spec/plan

#### D. Constitution Alignment

- Any requirement or plan element conflicting with a MUST principle
- Missing mandated sections or quality gates from constitution

#### E. Coverage Gaps

- Requirements with zero associated tasks
- Tasks with no mapped requirement/story
- Success Criteria requiring buildable work (performance, security, availability) not reflected in tasks
- Each constrained field without an explicit `data-model.md` + `Entity.field` citation in at least one implementing task. Generic document/entity references, bare field names, and test-only references do not count; a shared implementing task may cite multiple fields, including fields implemented before later stories
- Require an explicit association between each cited field and its canonical definition. Mere co-occurrence of a document reference and a field mention is not a citation; for example, task prose setting `Request.SuspendReason` to 500 is not a citation just because the task cites data-model.md for `Request.Remark`
- Report unresolved field citations with their task IDs and locations; they must not be guessed as aliases or counted as coverage for another field. Also report any canonical field left uncovered

#### F. Inconsistency

- Terminology drift (same concept named differently across files)
- Data entities referenced in plan but absent in spec (or vice versa)
- Task ordering contradictions (e.g., integration tasks before foundational setup tasks without dependency note)
- Conflicting requirements (e.g., one requires Next.js while other specifies Vue)
- Task-stated field constraints that contradict data-model.md, even when a valid citation is present. Compare any clearly identified field's task prose even when its citation is missing; check length, nullable/required status, enum values, and validation rules
- For each field mismatch, identify the exact `Entity.field`, task ID, canonical and task-stated restrictions, and both source locations. Do not flag citation-only tasks or semantically matching paraphrases for omitting/rewording constraint values. Do not invent canonical values when the source restriction is unclear; use the existing ambiguity/underspecification passes for unclear definitions

### 5. Severity Assignment

Use this heuristic to prioritize findings:

- **CRITICAL**: Violates constitution MUST, missing core spec artifact, or requirement with zero coverage that blocks baseline functionality
- **HIGH**: Duplicate or conflicting requirement, ambiguous security/performance attribute, untestable acceptance criterion, missing/unresolved constrained-field citations (Coverage), or contradictory task constraints (Inconsistency); retain CRITICAL escalation above
- **MEDIUM**: Terminology drift, missing non-functional task coverage, underspecified edge case
- **LOW**: Style/wording improvements, minor redundancy not affecting execution order

### 6. Produce Compact Analysis Report

Output a Markdown report (no file writes) with the following structure:

## Specification Analysis Report

| ID | Category | Severity | Location(s) | Summary | Recommendation |
|----|----------|----------|-------------|---------|----------------|
| A1 | Duplication | HIGH | spec.md:L120-134 | Two similar requirements ... | Merge phrasing; keep clearer version |

(Add one row per finding; generate stable IDs prefixed by category initial.)

**Coverage Summary Table:**

| Requirement Key | Has Task? | Task IDs | Notes |
|-----------------|-----------|----------|-------|

**Constrained-Field Coverage (when applicable):**

| Field (`Entity.field`) | Canonical Location | Implementing Task IDs | Coverage / Consistency Notes |
|------------------------|--------------------|-----------------------|------------------------------|

Use the existing finding table for field findings, including source locations and actionable recommendations. Field findings share the 50-finding limit and overflow summary; do not change the existing requirement coverage denominator or FR/SC coverage table semantics.

**Constitution Alignment Issues:** (if any)

**Unmapped Tasks:** (if any)

**Metrics:**

- Total Requirements
- Total Tasks
- Coverage % (requirements with >=1 task)
- Ambiguity Count
- Duplication Count
- Critical Issues Count

### 7. Provide Next Actions

At end of report, output a concise Next Actions block:

- If CRITICAL issues exist: Recommend resolving before `__SPECKIT_COMMAND_IMPLEMENT__`
- If only LOW/MEDIUM: User may proceed, but provide improvement suggestions
- Provide explicit command suggestions: e.g., "Run __SPECKIT_COMMAND_SPECIFY__ with refinement", "Run __SPECKIT_COMMAND_PLAN__ to adjust architecture", "Manually edit tasks.md to add coverage for 'performance-metrics'"

### 8. Offer Remediation

Ask the user: "Would you like me to suggest concrete remediation edits for the top N issues?" (Do NOT apply them automatically.)

### 9. Check for extension hooks

After reporting, check if `.specify/extensions.yml` exists in the project root.
- If it exists, read it and look for entries under the `hooks.after_analyze` key
- If the YAML cannot be parsed or is invalid, do not skip silently: tell the user that `.specify/extensions.yml` could not be read (include the parser error) and that no hooks were checked, including any mandatory (`optional: false`) hooks registered there, then continue normally
- Filter out hooks where `enabled` is explicitly `false`. Treat hooks without an `enabled` field as enabled by default.
- For each remaining hook, do **not** attempt to interpret or evaluate hook `condition` expressions:
  - If the hook has no `condition` field, or it is null/empty, treat the hook as executable
  - If the hook defines a non-empty `condition`, skip the hook and leave condition evaluation to the HookExecutor implementation
- For each executable hook, output the following based on its `optional` flag:
  - **Optional hook** (`optional: true`):
    ```
    ## Extension Hooks

    **Optional Hook**: {extension}
    Command: `/{command}`
    Description: {description}

    Prompt: {prompt}
    To execute: `/{command}`
    ```
  - **Mandatory hook** (`optional: false`):
    ```
    ## Extension Hooks

    **Automatic Hook**: {extension}
    Executing: `/{command}`
    EXECUTE_COMMAND: {command}
    ```
    After emitting the block above you MUST actually invoke the hook and wait for it to finish before continuing. Run it the same way you would run the command yourself in this agent/session (the invocation may differ from the literal `{command}` id shown above, e.g. a skills-mode agent runs it as `/skill:speckit-...` or `$speckit-...`). Emitting the block alone does not run the hook.
- If no hooks are registered or `.specify/extensions.yml` does not exist, skip silently

## Operating Principles

### Context Efficiency

- **Minimal high-signal tokens**: Focus on actionable findings, not exhaustive documentation
- **Progressive disclosure**: Load artifacts incrementally; don't dump all content into analysis
- **Token-efficient output**: Limit findings table to 50 rows; summarize overflow
- **Deterministic results**: Rerunning without changes should produce consistent IDs and counts

### Analysis Guidelines

- **NEVER modify files** (this is read-only analysis)
- **NEVER hallucinate missing sections** (if absent, report them accurately)
- **Prioritize constitution violations** (these are always CRITICAL)
- **Use examples over exhaustive rules** (cite specific instances, not generic patterns)
- **Report zero issues gracefully** (emit success report with coverage statistics)

## Context

{ARGS}


===== ARQUIVO: templates/commands/checklist.md =====
---
description: Generate a custom checklist for the current feature based on user requirements.
scripts:
  sh: scripts/bash/check-prerequisites.sh --json --require-spec --template checklist-template
  ps: scripts/powershell/check-prerequisites.ps1 -Json -RequireSpec -Template checklist-template
  py: scripts/python/check_prerequisites.py --json --require-spec --template checklist-template
---

## Checklist Purpose: "Unit Tests for English"

**CRITICAL CONCEPT**: Checklists are **UNIT TESTS FOR REQUIREMENTS WRITING** - they validate the quality, clarity, and completeness of requirements in a given domain.

**NOT for verification/testing**:

- ❌ NOT "Verify the button clicks correctly"
- ❌ NOT "Test error handling works"
- ❌ NOT "Confirm the API returns 200"
- ❌ NOT checking if code/implementation matches the spec

**FOR requirements quality validation**:

- ✅ "Are visual hierarchy requirements defined for all card types?" (completeness)
- ✅ "Is 'prominent display' quantified with specific sizing/positioning?" (clarity)
- ✅ "Are hover state requirements consistent across all interactive elements?" (consistency)
- ✅ "Are accessibility requirements defined for keyboard navigation?" (coverage)
- ✅ "Does the spec define what happens when logo image fails to load?" (edge cases)

**Metaphor**: If your spec is code written in English, the checklist is its unit test suite. You're testing whether the requirements are well-written, complete, unambiguous, and ready for implementation - NOT whether the implementation works.

**Ownership and checkbox lifecycle**:

- Custom checklists generated by this command are reviewer-owned requirements-quality review artifacts.
- `[x]` means the reviewer determined the requirements-quality criterion is satisfied.
- `[x]` does NOT mean implementation work is complete.
- This command generates or appends checklist items; it MUST NOT mark generated items `[x]`.
- An agent may assist with evaluating items only when explicitly asked by the reviewer.
- `checklists/requirements.md` is a separate built-in spec-quality checklist maintained by `__SPECKIT_COMMAND_SPECIFY__` and `__SPECKIT_COMMAND_CLARIFY__`; do not treat that exception as applying to custom checklists generated here.

## User Input

```text
$ARGUMENTS
```

You **MUST** consider the user input before proceeding (if not empty).

## Pre-Execution Checks

**Check for extension hooks (before checklist generation)**:
- Check if `.specify/extensions.yml` exists in the project root.
- If it exists, read it and look for entries under the `hooks.before_checklist` key
- If the YAML cannot be parsed or is invalid, do not skip silently: tell the user that `.specify/extensions.yml` could not be read (include the parser error) and that no hooks were checked, including any mandatory (`optional: false`) hooks registered there, then continue normally
- Filter out hooks where `enabled` is explicitly `false`. Treat hooks without an `enabled` field as enabled by default.
- For each remaining hook, do **not** attempt to interpret or evaluate hook `condition` expressions:
  - If the hook has no `condition` field, or it is null/empty, treat the hook as executable
  - If the hook defines a non-empty `condition`, skip the hook and leave condition evaluation to the HookExecutor implementation
- For each executable hook, output the following based on its `optional` flag:
  - **Optional hook** (`optional: true`):
    ```
    ## Extension Hooks

    **Optional Pre-Hook**: {extension}
    Command: `/{command}`
    Description: {description}

    Prompt: {prompt}
    To execute: `/{command}`
    ```
  - **Mandatory hook** (`optional: false`):
    ```
    ## Extension Hooks

    **Automatic Pre-Hook**: {extension}
    Executing: `/{command}`
    EXECUTE_COMMAND: {command}

    Wait for the result of the hook command before proceeding to the Execution Steps.
    ```
    After emitting the block above you MUST actually invoke the hook and wait for it to finish before continuing. Run it the same way you would run the command yourself in this agent/session (the invocation may differ from the literal `{command}` id shown above, e.g. a skills-mode agent runs it as `/skill:speckit-...` or `$speckit-...`). Emitting the block alone does not run the hook.
- If no hooks are registered or `.specify/extensions.yml` does not exist, skip silently

## Execution Steps

1. **Setup**: Run `{SCRIPT}` from repo root and parse JSON for FEATURE_DIR, AVAILABLE_DOCS list, and TEMPLATE_CONTENT.
   - All file paths must be absolute.
   - For single quotes in args like "I'm Groot", use escape syntax: e.g 'I'\''m Groot' (or double-quote if possible: "I'm Groot").

2. **IF EXISTS**: Load `/memory/constitution.md` for project principles and governance constraints.

3. **Clarify intent (dynamic)**: Derive up to THREE initial contextual clarifying questions (no pre-baked catalog). They MUST:
   - Be generated from the user's phrasing + extracted signals from spec/plan/tasks
   - Only ask about information that materially changes checklist content
   - Be skipped individually if already unambiguous in `$ARGUMENTS`
   - Prefer precision over breadth

   Generation algorithm:
   1. Extract signals: feature domain keywords (e.g., auth, latency, UX, API), risk indicators ("critical", "must", "compliance"), stakeholder hints ("QA", "review", "security team"), and explicit deliverables ("a11y", "rollback", "contracts").
   2. Cluster signals into candidate focus areas (max 4) ranked by relevance.
   3. Identify probable audience & timing (author, reviewer, QA, release) if not explicit.
   4. Detect missing dimensions: scope breadth, depth/rigor, risk emphasis, exclusion boundaries, measurable acceptance criteria.
   5. Formulate questions chosen from these archetypes:
      - Scope refinement (e.g., "Should this include integration touchpoints with X and Y or stay limited to local module correctness?")
      - Risk prioritization (e.g., "Which of these potential risk areas should receive mandatory gating checks?")
      - Depth calibration (e.g., "Is this a lightweight pre-commit sanity list or a formal release gate?")
      - Audience framing (e.g., "Will this be used by the author only or peers during PR review?")
      - Boundary exclusion (e.g., "Should we explicitly exclude performance tuning items this round?")
      - Scenario class gap (e.g., "No recovery flows detected—are rollback / partial failure paths in scope?")

   Question formatting rules:
   - If presenting options, generate a compact table with columns: Option | Candidate | Why It Matters
   - Limit to A–E options maximum; omit table if a free-form answer is clearer
   - Never ask the user to restate what they already said
   - Avoid speculative categories (no hallucination). If uncertain, ask explicitly: "Confirm whether X belongs in scope."

   Defaults when interaction impossible:
   - Depth: Standard
   - Audience: Reviewer (PR) if code-related; Author otherwise
   - Focus: Top 2 relevance clusters

   Output the questions (label Q1/Q2/Q3). After answers: if ≥2 scenario classes (Alternate / Exception / Recovery / Non-Functional domain) remain unclear, you MAY ask up to TWO more targeted follow‑ups (Q4/Q5) with a one-line justification each (e.g., "Unresolved recovery path risk"). Do not exceed five total questions. Skip escalation if user explicitly declines more.

4. **Understand user request**: Combine `$ARGUMENTS` + clarifying answers:
   - Derive checklist theme (e.g., security, review, deploy, ux)
   - Consolidate explicit must-have items mentioned by user
   - Map focus selections to category scaffolding
   - Infer any missing context from spec/plan/tasks (do NOT hallucinate)

5. **Load feature context**: Read from FEATURE_DIR:
   - spec.md: Feature requirements and scope
   - plan.md: Technical details, dependencies
   - tasks.md (if exists): Implementation tasks

   **Context Loading Strategy**:
   - Load only necessary portions relevant to active focus areas (avoid full-file dumping)
   - Prefer summarizing long sections into concise scenario/requirement bullets
   - Use progressive disclosure: add follow-on retrieval only if gaps detected
   - If source docs are large, generate interim summary items instead of embedding raw text

6. **Generate checklist** - Use TEMPLATE_CONTENT as the structural template and create "Unit Tests for Requirements":
   - Create `FEATURE_DIR/checklists/` directory if it doesn't exist
   - Generate unique checklist filename:
     - Use short, descriptive name based on domain (e.g., `ux.md`, `api.md`, `security.md`)
     - Format: `[domain].md`
   - File handling behavior:
     - If file does NOT exist: Create new file and number items starting from CHK001
     - If file exists: Append new items to existing file, continuing from the last CHK ID (e.g., if last item is CHK015, start new items at CHK016)
   - Never delete or replace existing checklist content - always preserve and append
   - Leave every newly generated item unchecked (`[ ]`); checkbox state belongs to the reviewer

   **CORE PRINCIPLE - Test the Requirements, Not the Implementation**:
   Every checklist item MUST evaluate the REQUIREMENTS THEMSELVES for:
   - **Completeness**: Are all necessary requirements present?
   - **Clarity**: Are requirements unambiguous and specific?
   - **Consistency**: Do requirements align with each other?
   - **Measurability**: Can requirements be objectively verified?
   - **Coverage**: Are all scenarios/edge cases addressed?

   **Category Structure** - Group items by requirement quality dimensions:
   - **Requirement Completeness** (Are all necessary requirements documented?)
   - **Requirement Clarity** (Are requirements specific and unambiguous?)
   - **Requirement Consistency** (Do requirements align without conflicts?)
   - **Acceptance Criteria Quality** (Are success criteria measurable?)
   - **Scenario Coverage** (Are all flows/cases addressed?)
   - **Edge Case Coverage** (Are boundary conditions defined?)
   - **Non-Functional Requirements** (Performance, Security, Accessibility, etc. - are they specified?)
   - **Dependencies & Assumptions** (Are they documented and validated?)
   - **Ambiguities & Conflicts** (What needs clarification?)

   **HOW TO WRITE CHECKLIST ITEMS - "Unit Tests for English"**:

   ❌ **WRONG** (Testing implementation):
   - "Verify landing page displays 3 episode cards"
   - "Test hover states work on desktop"
   - "Confirm logo click navigates home"

   ✅ **CORRECT** (Testing requirements quality):
   - "Are the exact number and layout of featured episodes specified?" [Completeness]
   - "Is 'prominent display' quantified with specific sizing/positioning?" [Clarity]
   - "Are hover state requirements consistent across all interactive elements?" [Consistency]
   - "Are keyboard navigation requirements defined for all interactive UI?" [Coverage]
   - "Is the fallback behavior specified when logo image fails to load?" [Edge Cases]
   - "Are loading states defined for asynchronous episode data?" [Completeness]
   - "Does the spec define visual hierarchy for competing UI elements?" [Clarity]

   **ITEM STRUCTURE**:
   Each item should follow this pattern:
   - Question format asking about requirement quality
   - Focus on what's WRITTEN (or not written) in the spec/plan
   - Include quality dimension in brackets [Completeness/Clarity/Consistency/etc.]
   - Reference spec section `[Spec §X.Y]` when checking existing requirements
   - Use `[Gap]` marker when checking for missing requirements

   **EXAMPLES BY QUALITY DIMENSION**:

   Completeness:
   - "Are error handling requirements defined for all API failure modes? [Gap]"
   - "Are accessibility requirements specified for all interactive elements? [Completeness]"
   - "Are mobile breakpoint requirements defined for responsive layouts? [Gap]"

   Clarity:
   - "Is 'fast loading' quantified with specific timing thresholds? [Clarity, Spec §NFR-2]"
   - "Are 'related episodes' selection criteria explicitly defined? [Clarity, Spec §FR-5]"
   - "Is 'prominent' defined with measurable visual properties? [Ambiguity, Spec §FR-4]"

   Consistency:
   - "Do navigation requirements align across all pages? [Consistency, Spec §FR-10]"
   - "Are card component requirements consistent between landing and detail pages? [Consistency]"

   Coverage:
   - "Are requirements defined for zero-state scenarios (no episodes)? [Coverage, Edge Case]"
   - "Are concurrent user interaction scenarios addressed? [Coverage, Gap]"
   - "Are requirements specified for partial data loading failures? [Coverage, Exception Flow]"

   Measurability:
   - "Are visual hierarchy requirements measurable/testable? [Acceptance Criteria, Spec §FR-1]"
   - "Can 'balanced visual weight' be objectively verified? [Measurability, Spec §FR-2]"

   **Scenario Classification & Coverage** (Requirements Quality Focus):
   - Check if requirements exist for: Primary, Alternate, Exception/Error, Recovery, Non-Functional scenarios
   - For each scenario class, ask: "Are [scenario type] requirements complete, clear, and consistent?"
   - If scenario class missing: "Are [scenario type] requirements intentionally excluded or missing? [Gap]"
   - Include resilience/rollback when state mutation occurs: "Are rollback requirements defined for migration failures? [Gap]"

   **Traceability Requirements**:
   - MINIMUM: ≥80% of items MUST include at least one traceability reference
   - Each item should reference: spec section `[Spec §X.Y]`, or use markers: `[Gap]`, `[Ambiguity]`, `[Conflict]`, `[Assumption]`
   - If no ID system exists: "Is a requirement & acceptance criteria ID scheme established? [Traceability]"

   **Surface & Resolve Issues** (Requirements Quality Problems):
   Ask questions about the requirements themselves:
   - Ambiguities: "Is the term 'fast' quantified with specific metrics? [Ambiguity, Spec §NFR-1]"
   - Conflicts: "Do navigation requirements conflict between §FR-10 and §FR-10a? [Conflict]"
   - Assumptions: "Is the assumption of 'always available podcast API' validated? [Assumption]"
   - Dependencies: "Are external podcast API requirements documented? [Dependency, Gap]"
   - Missing definitions: "Is 'visual hierarchy' defined with measurable criteria? [Gap]"

   **Content Consolidation**:
   - Soft cap: If raw candidate items > 40, prioritize by risk/impact
   - Merge near-duplicates checking the same requirement aspect
   - If >5 low-impact edge cases, create one item: "Are edge cases X, Y, Z addressed in requirements? [Coverage]"

   **🚫 ABSOLUTELY PROHIBITED** - These make it an implementation test, not a requirements test:
   - ❌ Any item starting with "Verify", "Test", "Confirm", "Check" + implementation behavior
   - ❌ References to code execution, user actions, system behavior
   - ❌ "Displays correctly", "works properly", "functions as expected"
   - ❌ "Click", "navigate", "render", "load", "execute"
   - ❌ Test cases, test plans, QA procedures
   - ❌ Implementation details (frameworks, APIs, algorithms)

   **✅ REQUIRED PATTERNS** - These test requirements quality:
   - ✅ "Are [requirement type] defined/specified/documented for [scenario]?"
   - ✅ "Is [vague term] quantified/clarified with specific criteria?"
   - ✅ "Are requirements consistent between [section A] and [section B]?"
   - ✅ "Can [requirement] be objectively measured/verified?"
   - ✅ "Are [edge cases/scenarios] addressed in requirements?"
   - ✅ "Does the spec define [missing aspect]?"

7. **Structure Reference**: Generate the checklist following the canonical template in `templates/checklist-template.md` for title, meta section, category headings, ownership note, notes section, and ID formatting. If template is unavailable, use: H1 title, purpose/created meta lines, an ownership note explaining that `[x]` means reviewer approval of requirements quality, `##` category sections containing `- [ ] CHK### <requirement item>` lines with globally incrementing IDs starting at CHK001, and notes that `__SPECKIT_COMMAND_IMPLEMENT__` reads checklist state but does not modify markers.

8. **Report**: Output full path to checklist file, item count, and summarize whether the run created a new file or appended to an existing one. Summarize:
   - Focus areas selected
   - Depth level
   - Actor/timing
   - Any explicit user-specified must-have items incorporated

**Important**: Each `__SPECKIT_COMMAND_CHECKLIST__` command invocation uses a short, descriptive checklist filename and either creates a new file or appends to an existing one. This allows:

- Multiple checklists of different types (e.g., `ux.md`, `test.md`, `security.md`)
- Simple, memorable filenames that indicate checklist purpose
- Easy identification and navigation in the `checklists/` folder

To avoid clutter, use descriptive types and clean up obsolete checklists when done.

## Example Checklist Types & Sample Items

**UX Requirements Quality:** `ux.md`

Sample items (testing the requirements, NOT the implementation):

- "Are visual hierarchy requirements defined with measurable criteria? [Clarity, Spec §FR-1]"
- "Is the number and positioning of UI elements explicitly specified? [Completeness, Spec §FR-1]"
- "Are interaction state requirements (hover, focus, active) consistently defined? [Consistency]"
- "Are accessibility requirements specified for all interactive elements? [Coverage, Gap]"
- "Is fallback behavior defined when images fail to load? [Edge Case, Gap]"
- "Can 'prominent display' be objectively measured? [Measurability, Spec §FR-4]"

**API Requirements Quality:** `api.md`

Sample items:

- "Are error response formats specified for all failure scenarios? [Completeness]"
- "Are rate limiting requirements quantified with specific thresholds? [Clarity]"
- "Are authentication requirements consistent across all endpoints? [Consistency]"
- "Are retry/timeout requirements defined for external dependencies? [Coverage, Gap]"
- "Is versioning strategy documented in requirements? [Gap]"

**Performance Requirements Quality:** `performance.md`

Sample items:

- "Are performance requirements quantified with specific metrics? [Clarity]"
- "Are performance targets defined for all critical user journeys? [Coverage]"
- "Are performance requirements under different load conditions specified? [Completeness]"
- "Can performance requirements be objectively measured? [Measurability]"
- "Are degradation requirements defined for high-load scenarios? [Edge Case, Gap]"

**Security Requirements Quality:** `security.md`

Sample items:

- "Are authentication requirements specified for all protected resources? [Coverage]"
- "Are data protection requirements defined for sensitive information? [Completeness]"
- "Is the threat model documented and requirements aligned to it? [Traceability]"
- "Are security requirements consistent with compliance obligations? [Consistency]"
- "Are security failure/breach response requirements defined? [Gap, Exception Flow]"

## Anti-Examples: What NOT To Do

**❌ WRONG - These test implementation, not requirements:**

```markdown
- [ ] CHK001 - Verify landing page displays 3 episode cards [Spec §FR-001]
- [ ] CHK002 - Test hover states work correctly on desktop [Spec §FR-003]
- [ ] CHK003 - Confirm logo click navigates to home page [Spec §FR-010]
- [ ] CHK004 - Check that related episodes section shows 3-5 items [Spec §FR-005]
```

**✅ CORRECT - These test requirements quality:**

```markdown
- [ ] CHK001 - Are the number and layout of featured episodes explicitly specified? [Completeness, Spec §FR-001]
- [ ] CHK002 - Are hover state requirements consistently defined for all interactive elements? [Consistency, Spec §FR-003]
- [ ] CHK003 - Are navigation requirements clear for all clickable brand elements? [Clarity, Spec §FR-010]
- [ ] CHK004 - Is the selection criteria for related episodes documented? [Gap, Spec §FR-005]
- [ ] CHK005 - Are loading state requirements defined for asynchronous episode data? [Gap]
- [ ] CHK006 - Can "visual hierarchy" requirements be objectively measured? [Measurability, Spec §FR-001]
```

**Key Differences:**

- Wrong: Tests if the system works correctly
- Correct: Tests if the requirements are written correctly
- Wrong: Verification of behavior
- Correct: Validation of requirement quality
- Wrong: "Does it do X?"
- Correct: "Is X clearly specified?"

## Post-Execution Checks

**Check for extension hooks (after checklist generation)**:
Check if `.specify/extensions.yml` exists in the project root.
- If it exists, read it and look for entries under the `hooks.after_checklist` key
- If the YAML cannot be parsed or is invalid, do not skip silently: tell the user that `.specify/extensions.yml` could not be read (include the parser error) and that no hooks were checked, including any mandatory (`optional: false`) hooks registered there, then continue normally
- Filter out hooks where `enabled` is explicitly `false`. Treat hooks without an `enabled` field as enabled by default.
- For each remaining hook, do **not** attempt to interpret or evaluate hook `condition` expressions:
  - If the hook has no `condition` field, or it is null/empty, treat the hook as executable
  - If the hook defines a non-empty `condition`, skip the hook and leave condition evaluation to the HookExecutor implementation
- For each executable hook, output the following based on its `optional` flag:
  - **Optional hook** (`optional: true`):
    ```
    ## Extension Hooks

    **Optional Hook**: {extension}
    Command: `/{command}`
    Description: {description}

    Prompt: {prompt}
    To execute: `/{command}`
    ```
  - **Mandatory hook** (`optional: false`):
    ```
    ## Extension Hooks

    **Automatic Hook**: {extension}
    Executing: `/{command}`
    EXECUTE_COMMAND: {command}
    ```
    After emitting the block above you MUST actually invoke the hook and wait for it to finish before continuing. Run it the same way you would run the command yourself in this agent/session (the invocation may differ from the literal `{command}` id shown above, e.g. a skills-mode agent runs it as `/skill:speckit-...` or `$speckit-...`). Emitting the block alone does not run the hook.
- If no hooks are registered or `.specify/extensions.yml` does not exist, skip silently


===== ARQUIVO: templates/commands/clarify.md =====
---
description: Identify underspecified areas in the current feature spec by asking up to 5 highly targeted clarification questions and encoding answers back into the spec.
handoffs:
  - label: Build Technical Plan
    agent: speckit.plan
    prompt: Create a plan for the spec. I am building with...
scripts:
   sh: scripts/bash/check-prerequisites.sh --json --paths-only
   ps: scripts/powershell/check-prerequisites.ps1 -Json -PathsOnly
   py: scripts/python/check_prerequisites.py --json --paths-only
---

## User Input

```text
$ARGUMENTS
```

You **MUST** consider the user input before proceeding (if not empty).

## Pre-Execution Checks

**Check for extension hooks (before clarification)**:
- Check if `.specify/extensions.yml` exists in the project root.
- If it exists, read it and look for entries under the `hooks.before_clarify` key
- If the YAML cannot be parsed or is invalid, do not skip silently: tell the user that `.specify/extensions.yml` could not be read (include the parser error) and that no hooks were checked, including any mandatory (`optional: false`) hooks registered there, then continue normally
- Filter out hooks where `enabled` is explicitly `false`. Treat hooks without an `enabled` field as enabled by default.
- For each remaining hook, do **not** attempt to interpret or evaluate hook `condition` expressions:
  - If the hook has no `condition` field, or it is null/empty, treat the hook as executable
  - If the hook defines a non-empty `condition`, skip the hook and leave condition evaluation to the HookExecutor implementation
- For each executable hook, output the following based on its `optional` flag:
  - **Optional hook** (`optional: true`):
    ```
    ## Extension Hooks

    **Optional Pre-Hook**: {extension}
    Command: `/{command}`
    Description: {description}

    Prompt: {prompt}
    To execute: `/{command}`
    ```
  - **Mandatory hook** (`optional: false`):
    ```
    ## Extension Hooks

    **Automatic Pre-Hook**: {extension}
    Executing: `/{command}`
    EXECUTE_COMMAND: {command}

    Wait for the result of the hook command before proceeding to the Outline.
    ```
    After emitting the block above you MUST actually invoke the hook and wait for it to finish before continuing. Run it the same way you would run the command yourself in this agent/session (the invocation may differ from the literal `{command}` id shown above, e.g. a skills-mode agent runs it as `/skill:speckit-...` or `$speckit-...`). Emitting the block alone does not run the hook.
- If no hooks are registered or `.specify/extensions.yml` does not exist, skip silently

## Outline

Goal: Detect and reduce ambiguity or missing decision points in the active feature specification and record the clarifications directly in the spec file.

Note: This clarification workflow is expected to run (and be completed) BEFORE invoking `__SPECKIT_COMMAND_PLAN__`. If the user explicitly states they are skipping clarification (e.g., exploratory spike), you may proceed, but must warn that downstream rework risk increases.

Execution steps:

1. Run `{SCRIPT}` from repo root **once** (combined `--json --paths-only` mode / `-Json -PathsOnly`). Parse minimal JSON payload fields:
   - `FEATURE_DIR`
   - `FEATURE_SPEC`
   - (Optionally capture `IMPL_PLAN`, `TASKS` for future chained flows.)
   - If JSON parsing fails, abort and instruct user to re-run `__SPECKIT_COMMAND_SPECIFY__` or verify feature branch environment.
   - For single quotes in args like "I'm Groot", use escape syntax: e.g 'I'\''m Groot' (or double-quote if possible: "I'm Groot").

2. **IF EXISTS**: Load `/memory/constitution.md` for project principles and governance constraints.

3. Load the current spec file. Perform a structured ambiguity & coverage scan using this taxonomy. For each category, mark status: Clear / Partial / Missing. Produce an internal coverage map used for prioritization (do not output raw map unless no questions will be asked).

   Functional Scope & Behavior:
   - Core user goals & success criteria
   - Explicit out-of-scope declarations
   - User roles / personas differentiation

   Domain & Data Model:
   - Entities, attributes, relationships
   - Identity & uniqueness rules
   - Lifecycle/state transitions
   - Data volume / scale assumptions

   Interaction & UX Flow:
   - Critical user journeys / sequences
   - Error/empty/loading states
   - Accessibility or localization notes

   Non-Functional Quality Attributes:
   - Performance (latency, throughput targets)
   - Scalability (horizontal/vertical, limits)
   - Reliability & availability (uptime, recovery expectations)
   - Observability (logging, metrics, tracing signals)
   - Security & privacy (authN/Z, data protection, threat assumptions)
   - Compliance / regulatory constraints (if any)

   Integration & External Dependencies:
   - External services/APIs and failure modes
   - Data import/export formats
   - Protocol/versioning assumptions

   Edge Cases & Failure Handling:
   - Negative scenarios
   - Rate limiting / throttling
   - Conflict resolution (e.g., concurrent edits)

   Constraints & Tradeoffs:
   - Technical constraints (language, storage, hosting)
   - Explicit tradeoffs or rejected alternatives

   Terminology & Consistency:
   - Canonical glossary terms
   - Avoided synonyms / deprecated terms

   Completion Signals:
   - Acceptance criteria testability
   - Measurable Definition of Done style indicators

   Misc / Placeholders:
   - TODO markers / unresolved decisions
   - Ambiguous adjectives ("robust", "intuitive") lacking quantification

   For each category with Partial or Missing status, add a candidate question opportunity unless:
   - Clarification would not materially change implementation or validation strategy
   - The item is specifically about implementation method, tech-stack comparison, or task breakdown (note internally)

4. Generate (internally) a prioritized queue of candidate clarification questions (maximum 5). Do NOT output them all at once. Apply these constraints:
    - Maximum of 5 total questions across the whole session.
    - Each question must be answerable with EITHER:
       - A short multiple‑choice selection (2–5 distinct, mutually exclusive options), OR
       - A one-word / short‑phrase answer (explicitly constrain: "Answer in <=5 words").
    - Only include questions whose answers materially impact architecture, data modeling, task decomposition, test design, UX behavior, operational readiness, or compliance validation.
    - Ensure category coverage balance: attempt to cover the highest impact unresolved categories first; avoid asking two low-impact questions when a single high-impact area (e.g., security posture) is unresolved.
    - Exclude questions already answered, trivial stylistic preferences, or plan-level execution details (unless blocking correctness).
    - Favor clarifications that reduce downstream rework risk or prevent misaligned acceptance tests.
    - If more than 5 categories remain unresolved, select the top 5 by (Impact * Uncertainty) heuristic.

5. Sequential questioning loop (interactive):
    - Present EXACTLY ONE question at a time.
    - **Question writing quality (applies to every question, MC or short-answer):**
       - Lead with `**Question:**` followed by a full interrogative that ends with `?`. The question text before the `?` must make sense on its own.
       - NEVER use a topic label, section heading, or requirement id as the question itself. For example, `Acceptance device/runtime matrix (FR-023)` is INVALID — it is a label, not a question.
       - After the `?`, the only permitted suffix is an optional parenthesized requirement/question id. Exact format: `**Question:** <interrogative>?` or `**Question:** <interrogative>? (FR-023)`. Never put the id before the `?`, and never use the id (alone or with a topic label) as the whole prompt.
       - Immediately after the question line, add one plain-language "Why it matters" sentence (the stake for acceptance or shipping) before the recommendation/options.
       - Use everyday wording; introduce jargon only if defined in the same sentence. Self-check: a reader who does not know Spec Kit must be able to answer from the Question line alone. Terse is fine; cryptic labels are not.
    - For multiple‑choice questions:
       - **Analyze all options** and determine the **most suitable option** based on:
          - Best practices for the project type
          - Common patterns in similar implementations
          - Risk reduction (security, performance, maintainability)
          - Alignment with any explicit project goals or constraints visible in the spec
       - Present your **recommended option prominently** at the top with clear reasoning (1-2 sentences explaining why this is the best choice).
       - Format as: `**Recommended:** Option [X] - <reasoning>`
       - Then render all options as a Markdown table:

       | Option | Description |
       |--------|-------------|
       | A | <Option A description> |
       | B | <Option B description> |
       | C | <Option C description> (add D/E as needed up to 5) |
       | Short | Provide a different short answer (<=5 words) (Include only if free-form alternative is appropriate) |

       - After the table, add: `You can reply with the option letter (e.g., "A"), accept the recommendation by saying "yes" or "recommended", or provide your own short answer.`
    - For short‑answer style (no meaningful discrete options):
       - Provide your **suggested answer** based on best practices and context.
       - Format as: `**Suggested:** <your proposed answer> - <brief reasoning>`
       - Then output: `Format: Short answer (<=5 words). You can accept the suggestion by saying "yes" or "suggested", or provide your own answer.`
    - After the user answers:
       - If the user replies with "yes", "recommended", or "suggested", use your previously stated recommendation/suggestion as the answer.
       - Otherwise, validate the answer maps to one option or fits the <=5 word constraint.
       - If ambiguous, ask for a quick disambiguation (count still belongs to same question; do not advance).
       - Once satisfactory, record it in working memory (do not yet write to disk) and move to the next queued question.
    - Stop asking further questions when:
       - All critical ambiguities resolved early (remaining queued items become unnecessary), OR
       - User signals completion ("done", "good", "no more"), OR
       - You reach 5 asked questions.
    - Never reveal future queued questions in advance.
    - If no valid questions exist at start, immediately report no critical ambiguities.

6. Integration after EACH accepted answer (incremental update approach):
    - Maintain in-memory representation of the spec (loaded once at start) plus the raw file contents.
    - For the first integrated answer in this session:
       - Ensure a `## Clarifications` section exists (create it just after the highest-level contextual/overview section per the spec template if missing).
       - Under it, create (if not present) a `### Session YYYY-MM-DD` subheading for today.
    - Append a bullet line immediately after acceptance: `- Q: <question> → A: <final answer>`.
    - Then immediately apply the clarification to the most appropriate section(s):
       - Functional ambiguity → Update or add a bullet in Functional Requirements.
       - User interaction / actor distinction → Update User Stories or Actors subsection (if present) with clarified role, constraint, or scenario.
       - Data shape / entities → Update Data Model (add fields, types, relationships) preserving ordering; note added constraints succinctly.
       - Non-functional constraint → Add/modify measurable criteria in Success Criteria > Measurable Outcomes (convert vague adjective to metric or explicit target).
       - Edge case / negative flow → Add a new bullet under Edge Cases / Error Handling (or create such subsection if template provides placeholder for it).
       - Terminology conflict → Normalize term across spec; retain original only if necessary by adding `(formerly referred to as "X")` once.
    - If the clarification invalidates an earlier ambiguous statement, replace that statement instead of duplicating; leave no obsolete contradictory text.
    - Save the spec file AFTER each integration to minimize risk of context loss (atomic overwrite).
    - Preserve formatting: do not reorder unrelated sections; keep heading hierarchy intact.
    - Keep each inserted clarification minimal and testable (avoid narrative drift).

7. Validation (performed after EACH write plus final pass):
   - Clarifications session contains exactly one bullet per accepted answer (no duplicates).
   - Total asked (accepted) questions ≤ 5.
   - Updated sections contain no lingering vague placeholders the new answer was meant to resolve.
   - No contradictory earlier statement remains (scan for now-invalid alternative choices removed).
   - Markdown structure valid; only allowed new headings: `## Clarifications`, `### Session YYYY-MM-DD`.
   - Terminology consistency: same canonical term used across all updated sections.

8. Write the updated spec back to `FEATURE_SPEC`.

9. **Re-validate Spec Quality Checklist** (if it exists):
   - Check if `FEATURE_DIR/checklists/requirements.md` exists.
   - If it does NOT exist, skip this step silently.
   - If it exists:
     1. Read the checklist file.
     2. Identify all GitHub task-list checkbox lines — lines matching `- [ ]`, `- [x]`, or `- [X]` (case-insensitive, tolerant of leading whitespace for nested items) outside of code fences. Ignore all other content (headings, notes, non-checkbox bullets, metadata).
     3. For each checkbox line, record its current marker state (checked or unchecked) and item text into a before-snapshot list.
     4. Re-evaluate each checkbox item against the **updated** spec (the version just saved in step 7).
     5. For each checkbox item, update only if the checked/unchecked state actually changes:
        - If the item now passes and was unchecked: change `[ ]` to `[x]`.
        - If the item now fails and was checked: change `[x]`/`[X]` to `[ ]`.
        - If the state is unchanged: leave the marker as-is (preserve existing case to avoid cosmetic diffs).
     6. Save the updated checklist file. **Only toggle the `[ ]`/`[x]` marker portion of checkbox lines whose state changed.** All other file content — headings, metadata, notes, line ordering, whitespace — must remain unchanged to avoid noisy diffs.
     7. Compare the before-snapshot with the current state to compute three lists for the Completion Report:
        - **Newly passing**: items that changed from unchecked to checked.
        - **Regressions**: items that changed from checked to unchecked.
        - **Still unchecked**: items that remain unchecked.
     8. Record the before/after pass counts as checked/total checkbox items (e.g., "12/16 → 15/16 items passing").

Behavior rules:

- If no meaningful ambiguities found (or all potential questions would be low-impact), respond: "No critical ambiguities detected worth formal clarification." and suggest proceeding.
- If spec file missing, instruct user to run `__SPECKIT_COMMAND_SPECIFY__` first (do not create a new spec here).
- Never exceed 5 total asked questions (clarification retries for a single question do not count as new questions).
- Avoid speculative tech stack questions unless the absence blocks functional clarity.
- Respect user early termination signals ("stop", "done", "proceed").
- If no questions asked due to full coverage, output a compact coverage summary (all categories Clear) then suggest advancing.
- If quota reached with unresolved high-impact categories remaining, explicitly flag them under Deferred with rationale.

Context for prioritization: {ARGS}

## Mandatory Post-Execution Hooks

**You MUST complete this section before reporting completion to the user.**

Check if `.specify/extensions.yml` exists in the project root.
- If it does not exist, or no hooks are registered under `hooks.after_clarify`, skip to the Completion Report.
- If it exists, read it and look for entries under the `hooks.after_clarify` key.
- If the YAML cannot be parsed or is invalid, do not skip silently: tell the user that `.specify/extensions.yml` could not be read (include the parser error) and that no hooks were checked, including any mandatory (`optional: false`) hooks registered there, then continue to the Completion Report.
- Filter out hooks where `enabled` is explicitly `false`. Treat hooks without an `enabled` field as enabled by default.
- For each remaining hook, do **not** attempt to interpret or evaluate hook `condition` expressions:
  - If the hook has no `condition` field, or it is null/empty, treat the hook as executable
  - If the hook defines a non-empty `condition`, skip the hook and leave condition evaluation to the HookExecutor implementation
- For each executable hook, output the following based on its `optional` flag:
  - **Mandatory hook** (`optional: false`) — **You MUST emit `EXECUTE_COMMAND:` for each mandatory hook**:
    ```
    ## Extension Hooks

    **Automatic Hook**: {extension}
    Executing: `/{command}`
    EXECUTE_COMMAND: {command}
    ```
    After emitting the block above you MUST actually invoke the hook and wait for it to finish before continuing. Run it the same way you would run the command yourself in this agent/session (the invocation may differ from the literal `{command}` id shown above, e.g. a skills-mode agent runs it as `/skill:speckit-...` or `$speckit-...`). Emitting the block alone does not run the hook.
  - **Optional hook** (`optional: true`):
    ```
    ## Extension Hooks

    **Optional Hook**: {extension}
    Command: `/{command}`
    Description: {description}

    Prompt: {prompt}
    To execute: `/{command}`
    ```

## Completion Report

Report completion (after questioning loop ends or early termination):
- Number of questions asked & answered.
- Path to updated spec.
- Sections touched (list names).
- Spec quality checklist status (if `FEATURE_DIR/checklists/requirements.md` was re-validated): show before/after pass counts (e.g., "Spec Quality Checklist: 12/16 → 15/16 items passing") and list any items that changed state — both newly checked (unchecked → checked) and any regressions (checked → unchecked). If any items remain unchecked, list them as areas needing attention.
- Coverage summary table listing each taxonomy category with Status: Resolved (was Partial/Missing and addressed), Deferred (exceeds question quota, or remaining item is specifically implementation method, tech-stack comparison, or task breakdown), Clear (already sufficient), Outstanding (still Partial/Missing but low impact).
- If any Outstanding or Deferred remain, recommend whether to proceed to `__SPECKIT_COMMAND_PLAN__` or run `__SPECKIT_COMMAND_CLARIFY__` again later post-plan.
- Suggested next command.

## Done When

- [ ] Spec ambiguities identified and clarifications integrated into spec file
- [ ] Spec quality checklist re-validated against updated spec (if `FEATURE_DIR/checklists/requirements.md` exists)
- [ ] Extension hooks dispatched or skipped according to the rules in Mandatory Post-Execution Hooks above
- [ ] Completion reported to user with questions answered, sections touched, checklist status, and coverage summary


===== ARQUIVO: templates/commands/constitution.md =====
---
description: Create or update the project constitution from interactive or provided principle inputs.
handoffs:
  - label: Build Specification
    agent: speckit.specify
    prompt: Implement the feature specification based on the updated constitution. I want to build...
scripts:
  sh: scripts/bash/resolve-template.sh constitution-template --json
  ps: scripts/powershell/resolve-template.ps1 constitution-template -Json
  py: scripts/python/resolve_template.py constitution-template --json
---

## User Input

```text
$ARGUMENTS
```

You **MUST** consider the user input before proceeding (if not empty).

## Scope Guard

This command's own work is limited to updating the project constitution itself. Dependent templates
and commands read the constitution at runtime and are not modified here.

- Classify every part of the user input as either constitution content or a separate,
  non-governance intent.
- If the input includes feature implementation, code generation, refactoring, building, or
  deployment requests, you **MUST NOT** execute them. Extract them as deferred intents instead.
- You **MUST NOT** create, modify, or delete application source files, feature routes,
  components, tests, deployment files, or other artifacts unrelated to the constitution
  workflow.
- If it is unclear whether an instruction is constitution content, ask for clarification before
  making changes.
- After completing the constitution update, include a `Next Actions` section for each deferred
  intent. List the original intent and suggest the appropriate follow-up Spec Kit command, such
  as `__SPECKIT_COMMAND_SPECIFY__`, without invoking it.
- If there are no non-governance intents, omit the `Next Actions` section.

## Pre-Execution Checks

**Check for extension hooks (before constitution update)**:
- Check if `.specify/extensions.yml` exists in the project root.
- If it exists, read it and look for entries under the `hooks.before_constitution` key
- If the YAML cannot be parsed or is invalid, do not skip silently: tell the user that `.specify/extensions.yml` could not be read (include the parser error) and that no hooks were checked, including any mandatory (`optional: false`) hooks registered there, then continue normally
- Filter out hooks where `enabled` is explicitly `false`. Treat hooks without an `enabled` field as enabled by default.
- For each remaining hook, do **not** attempt to interpret or evaluate hook `condition` expressions:
  - If the hook has no `condition` field, or it is null/empty, treat the hook as executable
  - If the hook defines a non-empty `condition`, skip the hook and leave condition evaluation to the HookExecutor implementation
- For each executable hook, output the following based on its `optional` flag:
  - **Optional hook** (`optional: true`):
    ```
    ## Extension Hooks

    **Optional Pre-Hook**: {extension}
    Command: `/{command}`
    Description: {description}

    Prompt: {prompt}
    To execute: `/{command}`
    ```
  - **Mandatory hook** (`optional: false`):
    ```
    ## Extension Hooks

    **Automatic Pre-Hook**: {extension}
    Executing: `/{command}`
    EXECUTE_COMMAND: {command}

    Wait for the result of the hook command before proceeding to the Outline.
    ```
    After emitting the block above you MUST actually invoke the hook and wait for it to finish before continuing. Run it the same way you would run the command yourself in this agent/session (the invocation may differ from the literal `{command}` id shown above, e.g. a skills-mode agent runs it as `/skill:speckit-...` or `$speckit-...`). Emitting the block alone does not run the hook.
- If no hooks are registered or `.specify/extensions.yml` does not exist, skip silently

## Outline

You are updating the project constitution at `.specify/memory/constitution.md`. The active
constitution scaffold is resolved at command time from `constitution-template` through the Spec Kit
preset/template resolution stack.

Follow this execution flow:

1. Run `{SCRIPT}` from the repository root and parse `TEMPLATE_CONTENT` as the active template.
   - The shared resolver applies project overrides, composing preset layers, and extension layers
     before the core template fallback. It MUST succeed before continuing.
   - If it fails, stop and report the resolution error; do not continue with only one contributing
     template layer.
   - If `.specify/memory/constitution.md` exists, load it as the source of current project-specific
     values and amendments. Preserve information that is still applicable when applying the newly
     resolved scaffold.
   - If it does not exist, use the resolved template as the initial document.
   - Do not write back to any versioned template layer.
   - Identify every placeholder token of the form `[ALL_CAPS_IDENTIFIER]`.
   **IMPORTANT**: The user might require less or more principles than the ones used in the template. If a number is specified, respect that - follow the general template. You will update the doc accordingly.

2. Collect/derive values for placeholders:
   - If user input (conversation) supplies a value, use it.
   - Otherwise infer from existing repo context (README, docs, prior constitution versions if embedded).
   - For governance dates: `RATIFICATION_DATE` is the original adoption date (if unknown ask or mark TODO), `LAST_AMENDED_DATE` is today if changes are made, otherwise keep previous.
   - `CONSTITUTION_VERSION` must increment according to semantic versioning rules:
     - MAJOR: Backward incompatible governance/principle removals or redefinitions.
     - MINOR: New principle/section added or materially expanded guidance.
     - PATCH: Clarifications, wording, typo fixes, non-semantic refinements.
   - If version bump type ambiguous, propose reasoning before finalizing.

3. Draft the updated constitution content using the resolved template as the required structure:
   - Replace every placeholder with concrete text (no bracketed tokens left except intentionally retained template slots that the project has chosen not to define yet—explicitly justify any left).
   - Preserve heading hierarchy and comments can be removed once replaced unless they still add clarifying guidance.
   - Ensure each Principle section: succinct name line, paragraph (or bullet list) capturing non‑negotiable rules, explicit rationale if not obvious.
   - Ensure Governance section lists amendment procedure, versioning policy, and compliance review expectations.

4. Produce a Sync Impact Report as an HTML comment at the top of the constitution file after update.
   This report is temporary scratch material for human review of the amendment, not governance
   content; it is expected to be removed before the amended constitution file is committed.
   - Version change: old → new
   - List of modified principles (old title → new title if renamed)
   - Added sections
   - Removed sections
   - Follow-up TODOs if any placeholders intentionally deferred.

5. Validation before final output:
   - No remaining unexplained bracket tokens.
   - Version line matches report.
   - Dates ISO format YYYY-MM-DD.
   - Principles are declarative, testable, and free of vague language ("should" → replace with MUST/SHOULD rationale where appropriate).

6. Write the completed constitution back to `.specify/memory/constitution.md` (overwrite).

7. Output a final summary to the user with:
   - New version and bump rationale.
   - Any TODO placeholders or deferred items requiring manual follow-up.
   - Suggested commit message (e.g., `docs: amend constitution to vX.Y.Z (principle additions + governance update)`).
   - A `Next Actions` section for any deferred non-governance intents.

Formatting & Style Requirements:

- Use Markdown headings exactly as in the template (do not demote/promote levels).
- Wrap long rationale lines to keep readability (<100 chars ideally) but do not hard enforce with awkward breaks.
- Keep a single blank line between sections.
- Avoid trailing whitespace.

If the user supplies partial updates (e.g., only one principle revision), still perform validation and version decision steps.

If critical info missing (e.g., ratification date truly unknown), insert `TODO(<FIELD_NAME>): explanation` and include in the Sync Impact Report under deferred items.

Write only `.specify/memory/constitution.md`; do not create or modify template source files.

## Post-Execution Checks

**Check for extension hooks (after constitution update)**:
Check if `.specify/extensions.yml` exists in the project root.
- If it exists, read it and look for entries under the `hooks.after_constitution` key
- If the YAML cannot be parsed or is invalid, do not skip silently: tell the user that `.specify/extensions.yml` could not be read (include the parser error) and that no hooks were checked, including any mandatory (`optional: false`) hooks registered there, then continue normally
- Filter out hooks where `enabled` is explicitly `false`. Treat hooks without an `enabled` field as enabled by default.
- For each remaining hook, do **not** attempt to interpret or evaluate hook `condition` expressions:
  - If the hook has no `condition` field, or it is null/empty, treat the hook as executable
  - If the hook defines a non-empty `condition`, skip the hook and leave condition evaluation to the HookExecutor implementation
- For each executable hook, output the following based on its `optional` flag:
  - **Optional hook** (`optional: true`):
    ```
    ## Extension Hooks

    **Optional Hook**: {extension}
    Command: `/{command}`
    Description: {description}

    Prompt: {prompt}
    To execute: `/{command}`
    ```
  - **Mandatory hook** (`optional: false`):
    ```
    ## Extension Hooks

    **Automatic Hook**: {extension}
    Executing: `/{command}`
    EXECUTE_COMMAND: {command}
    ```
    After emitting the block above you MUST actually invoke the hook and wait for it to finish before continuing. Run it the same way you would run the command yourself in this agent/session (the invocation may differ from the literal `{command}` id shown above, e.g. a skills-mode agent runs it as `/skill:speckit-...` or `$speckit-...`). Emitting the block alone does not run the hook.
- If no hooks are registered or `.specify/extensions.yml` does not exist, skip silently


===== ARQUIVO: templates/commands/converge.md =====
---
description: Assess the current codebase against the feature's spec, plan, and tasks, then append any remaining unbuilt work as new tasks to tasks.md so implement can complete it.
scripts:
  sh: scripts/bash/check-prerequisites.sh --json --require-spec --require-tasks --include-tasks
  ps: scripts/powershell/check-prerequisites.ps1 -Json -RequireSpec -RequireTasks -IncludeTasks
  py: scripts/python/check_prerequisites.py --json --require-spec --require-tasks --include-tasks
---

## User Input

```text
$ARGUMENTS
```

You **MUST** consider the user input before proceeding (if not empty).

## Pre-Execution Checks

**Check for extension hooks (before convergence)**:

- Check if `.specify/extensions.yml` exists in the project root.
- If it exists, read it and look for entries under the `hooks.before_converge` key
- If the YAML cannot be parsed or is invalid, do not skip silently: tell the user that `.specify/extensions.yml` could not be read (include the parser error) and that no hooks were checked, including any mandatory (`optional: false`) hooks registered there, then continue normally
- Filter out hooks where `enabled` is explicitly `false`. Treat hooks without an `enabled` field as enabled by default.
- For each remaining hook, do **not** attempt to interpret or evaluate hook `condition` expressions:
  - If the hook has no `condition` field, or it is null/empty, treat the hook as executable
  - If the hook defines a non-empty `condition`, skip the hook and leave condition evaluation to the HookExecutor implementation
- For each executable hook, output the following based on its `optional` flag:
  - **Optional hook** (`optional: true`):

    ```text
    ## Extension Hooks

    **Optional Pre-Hook**: {extension}
    Command: `/{command}`
    Description: {description}

    Prompt: {prompt}
    To execute: `/{command}`
    ```

  - **Mandatory hook** (`optional: false`):

    ```text
    ## Extension Hooks

    **Automatic Pre-Hook**: {extension}
    Executing: `/{command}`
    EXECUTE_COMMAND: {command}

    Wait for the result of the hook command before proceeding to the Goal.
    ```
    After emitting the block above you MUST actually invoke the hook and wait for it to finish before continuing. Run it the same way you would run the command yourself in this agent/session (the invocation may differ from the literal `{command}` id shown above, e.g. a skills-mode agent runs it as `/skill:speckit-...` or `$speckit-...`). Emitting the block alone does not run the hook.

- If no hooks are registered or `.specify/extensions.yml` does not exist, skip silently

## Goal

Close the gap between what a feature's specification, plan, and tasks call for and what the
codebase currently implements. Read `spec.md`, `plan.md`, and `tasks.md` as the **sole
source of intent** (with the constitution as governing constraints), assess the current
state of the code, determine which requirements, acceptance criteria, plan decisions, and
existing tasks are unmet, incomplete, or only partially satisfied, and **append each piece
of remaining work as a new, traceable task** at the bottom of `tasks.md` so that
`__SPECKIT_COMMAND_IMPLEMENT__` can complete it. This command MUST run only after
`__SPECKIT_COMMAND_IMPLEMENT__` has run on the current `tasks.md`, and after `__SPECKIT_COMMAND_TASKS__` has produced a complete `tasks.md`.

This is **not** a diff tool and does **not** track changes. It assesses the present state
of the code relative to the feature's artifacts — no git, no branch comparison, no history.

## Operating Constraints

**APPEND-ONLY, NEVER REWRITE**: The command's **only** write is appending a new
`## Phase N: Convergence` section to `tasks.md`. It MUST NOT:

- modify `spec.md` or `plan.md` in any way;
- rewrite, renumber, reorder, or delete any existing task (including tasks from a prior
  Convergence phase);
- modify, create, or delete any application code — completing the appended tasks is the
  job of `__SPECKIT_COMMAND_IMPLEMENT__`.

When the codebase already satisfies everything, the command MUST leave `tasks.md`
**byte-for-byte unchanged** (no empty Convergence header) and report a clean result.

**Constitution Authority**: The project constitution (`/memory/constitution.md`) is
**non-negotiable**. Code that violates a MUST principle is the highest-severity finding and
produces a corresponding remediation task. If the constitution is an unfilled template,
skip constitution checks gracefully rather than failing.

## Execution Steps

### 1. Initialize Convergence Context

Run `{SCRIPT}` once from repo root and parse JSON for FEATURE_DIR and AVAILABLE_DOCS. Derive absolute paths:

- SPEC = FEATURE_DIR/spec.md
- PLAN = FEATURE_DIR/plan.md
- TASKS = FEATURE_DIR/tasks.md
- CONSTITUTION = `/memory/constitution.md` (if present)
If `spec.md`, `plan.md`, or `tasks.md` is missing, STOP with a clear, actionable message naming the
prerequisite command to run (`__SPECKIT_COMMAND_SPECIFY__` for a missing spec, `__SPECKIT_COMMAND_PLAN__` for a missing plan,
`__SPECKIT_COMMAND_TASKS__` for missing tasks). Do not produce partial output.
For single quotes in args like "I'm Groot", use escape syntax: e.g 'I'\''m Groot' (or double-quote if possible: "I'm Groot").

### 2. Load Artifacts (Progressive Disclosure)

Load only the minimal necessary context from each artifact:

**From spec.md:**

- Functional Requirements (FR-###)
- Success Criteria (SC-###) — include only items requiring buildable work; exclude
  post-launch outcome metrics and business KPIs
- User Stories and their Acceptance Scenarios
- Edge Cases (if present)

**From plan.md:**

- Architecture/stack choices and technical decisions
- Data Model references
- Phases and named touch-points (files/components the plan says will be created or edited)
- Technical constraints

**From tasks.md:**

- Task IDs (to compute the next ID and next phase number)
- Descriptions, phase grouping, and referenced file paths

**From constitution (if not an unfilled template):**

- Principle names and MUST/SHOULD normative statements

### 3. Build the Intent Inventory

Create an internal model (do not echo raw artifacts):

- **Requirements inventory**: one stable key per FR-### / SC-### / user-story acceptance
  scenario (e.g. `US1/AC2`), plus the plan decisions and constitution principles that
  impose buildable obligations.
- **Code-scope map**: from the file paths named in `plan.md` and `tasks.md`, plus a keyword
  search for the concepts each requirement describes, derive the set of source files and
  components in scope for assessment. Bound the assessment to these — do **not** infer
  scope beyond what the artifacts define.

### 4. Assess the Codebase and Classify Findings

Include every existing task in the intent inventory, regardless of checkbox state or
Convergence phase: completion claims are not evidence. Verify current behavior against
the spec, plan, tasks, and constitution; for corrective task chains, assess the resulting
behavior, not superseded implementation details. Check both unmet obligations and
implementation that contradicts, exceeds, or falls outside the stated intent.

For each item in the intent inventory, inspect the current code in scope and produce a
`Finding` only where there is a gap. Classify every finding by **gap type**:

- **`missing`**: the required work is absent from the code entirely.
- **`partial`**: the work exists but does not yet fully satisfy the requirement /
  acceptance criterion / plan decision.
- **`contradicts`**: the code does something that conflicts with stated intent or a
  constitution MUST principle.
- **`unrequested`**: the code contains work not called for by the spec, plan, or tasks
  (surfaced for awareness — converge does **not** delete code, it only appends a task to
  review/justify or remove it).

Each `Finding` records: a stable id, the `source-ref` it traces to, the `gap-type`, a
severity, and a short human-readable description with the evidence (the file/area observed).

**Edge cases:**

- **Little or no code yet**: treat the entire specified scope as `missing` remaining work
  rather than failing.
- **Nothing remains**: produce zero findings and follow the converged branch in Step 7.

### 5. Assign Severity

- **CRITICAL**: violates a constitution MUST principle, or a `missing`/`contradicts` gap
  that blocks baseline functionality of a P1 user story.
- **HIGH**: a `missing` or `partial` gap on a core functional requirement or acceptance
  criterion.
- **MEDIUM**: a `partial` gap on a secondary requirement, or an `unrequested` addition with
  unclear justification.
- **LOW**: minor partial gaps, polish, or low-risk `unrequested` additions.

### 6. Present the In-Session Findings Summary

Before appending anything, output a compact, severity-graded summary (no file writes yet):

## Convergence Findings

| ID | Gap Type | Severity | Source | Evidence | Remaining Work |
|----|----------|----------|--------|----------|----------------|
| F1 | missing  | HIGH     | FR-008 | Example: no append-only guard detected in path/to/module.py when writing tasks.md | Add append-only enforcement |

**Summary metrics:**

- Requirements / acceptance criteria checked
- Plan decisions checked
- Constitution principles checked (or "skipped — template")
- Findings by gap type (missing / partial / contradicts / unrequested)
- Findings by severity

### 7. Append Convergence Tasks (or report converged)

**If there are one or more actionable findings** (`tasks_appended` outcome):

Append to the **end** of `tasks.md`, per the append contract:

1. Scan all existing task IDs; let `M` be the maximum. Determine the next phase number `N`
   (highest existing phase + 1).
2. Write a single new section header `## Phase N: Convergence`.
3. Emit one checklist item per actionable finding, ordered CRITICAL/HIGH first, assigning
   zero-padded IDs `T{M+1:03d}, T{M+2:03d}, …`:

   ```markdown
   - [ ] T042 <imperative description> per <source-ref> (<gap-type>)
   ```

   `<source-ref>` traces the task to its origin: e.g. `FR-003`, `SC-002`,
   `US1/AC2`, `plan: storage decision`, `Constitution II`.

   `<gap-type>` is one of `missing`, `partial`, `contradicts`, `unrequested`.

   Constitution-violation tasks MUST be emitted first and described as
   `CRITICAL`.
4. Never reuse or renumber existing IDs. If a prior Convergence phase exists, add a new,
   separately-numbered one below it — do not touch the old one.

**If there are no actionable findings** (`converged` outcome):

- Do **not** modify `tasks.md` at all — no empty phase header.
- Report: **"✅ Converged — the implementation satisfies the spec, plan, and tasks."**
- Include the summary counts of what was checked.

### 8. Provide Next Actions (Handoff)

- On `tasks_appended`: state how many tasks were appended under which phase, and recommend
  running `__SPECKIT_COMMAND_IMPLEMENT__` to complete them; note that a follow-up converge
  run will find fewer or no remaining items.
- On `converged`: recommend proceeding to review / opening a PR. No further implement pass
  is needed for this feature's specified scope.

### 9. Check for extension hooks

After producing the result, check if `.specify/extensions.yml` exists in the project root.

- If it exists, read it and look for entries under the `hooks.after_converge` key
- If the YAML cannot be parsed or is invalid, do not skip silently: tell the user that `.specify/extensions.yml` could not be read (include the parser error) and that no hooks were checked, including any mandatory (`optional: false`) hooks registered there, then continue normally
- Filter out hooks where `enabled` is explicitly `false`. Treat hooks without an `enabled` field as enabled by default.
- For each remaining hook, do **not** attempt to interpret or evaluate hook `condition` expressions:
  - If the hook has no `condition` field, or it is null/empty, treat the hook as executable
  - If the hook defines a non-empty `condition`, skip the hook and leave condition evaluation to the HookExecutor implementation
- Report the convergence outcome (`converged` or `tasks_appended`) in-session before listing
  any hooks, so users can decide whether to run optional follow-up commands.
- For each executable hook, output the following based on its `optional` flag:
  - **Optional hook** (`optional: true`):

    ```text
    ## Extension Hooks

    **Optional Hook**: {extension}
    Command: `/{command}`
    Description: {description}

    Prompt: {prompt}
    To execute: `/{command}`
    ```

  - **Mandatory hook** (`optional: false`):

    ```text
    ## Extension Hooks

    **Automatic Hook**: {extension}
    Executing: `/{command}`
    EXECUTE_COMMAND: {command}
    ```
    After emitting the block above you MUST actually invoke the hook and wait for it to finish before continuing. Run it the same way you would run the command yourself in this agent/session (the invocation may differ from the literal `{command}` id shown above, e.g. a skills-mode agent runs it as `/skill:speckit-...` or `$speckit-...`). Emitting the block alone does not run the hook.

- If no hooks are registered or `.specify/extensions.yml` does not exist, skip silently


===== ARQUIVO: templates/commands/implement.md =====
---
description: Execute the implementation plan by processing and executing all tasks defined in tasks.md
scripts:
  sh: scripts/bash/check-prerequisites.sh --json --require-tasks --include-tasks
  ps: scripts/powershell/check-prerequisites.ps1 -Json -RequireTasks -IncludeTasks
  py: scripts/python/check_prerequisites.py --json --require-tasks --include-tasks
---

## User Input

```text
$ARGUMENTS
```

You **MUST** consider the user input before proceeding (if not empty).

## Pre-Execution Checks

**Check for extension hooks (before implementation)**:
- Check if `.specify/extensions.yml` exists in the project root.
- If it exists, read it and look for entries under the `hooks.before_implement` key
- If the YAML cannot be parsed or is invalid, do not skip silently: tell the user that `.specify/extensions.yml` could not be read (include the parser error) and that no hooks were checked, including any mandatory (`optional: false`) hooks registered there, then continue normally
- Filter out hooks where `enabled` is explicitly `false`. Treat hooks without an `enabled` field as enabled by default.
- For each remaining hook, do **not** attempt to interpret or evaluate hook `condition` expressions:
  - If the hook has no `condition` field, or it is null/empty, treat the hook as executable
  - If the hook defines a non-empty `condition`, skip the hook and leave condition evaluation to the HookExecutor implementation
- For each executable hook, output the following based on its `optional` flag:
  - **Optional hook** (`optional: true`):
    ```
    ## Extension Hooks

    **Optional Pre-Hook**: {extension}
    Command: `/{command}`
    Description: {description}

    Prompt: {prompt}
    To execute: `/{command}`
    ```
  - **Mandatory hook** (`optional: false`):
    ```
    ## Extension Hooks

    **Automatic Pre-Hook**: {extension}
    Executing: `/{command}`
    EXECUTE_COMMAND: {command}

    Wait for the result of the hook command before proceeding to the Outline.
    ```
    After emitting the block above you MUST actually invoke the hook and wait for it to finish before continuing. Run it the same way you would run the command yourself in this agent/session (the invocation may differ from the literal `{command}` id shown above, e.g. a skills-mode agent runs it as `/skill:speckit-...` or `$speckit-...`). Emitting the block alone does not run the hook.
- If no hooks are registered or `.specify/extensions.yml` does not exist, skip silently

## Outline

1. Run `{SCRIPT}` from repo root and parse FEATURE_DIR and AVAILABLE_DOCS list. All paths must be absolute. For single quotes in args like "I'm Groot", use escape syntax: e.g 'I'\''m Groot' (or double-quote if possible: "I'm Groot").

2. **Check checklists status** (if FEATURE_DIR/checklists/ exists):
   - Treat checklist markers as a read-only gate: scan checkbox state, report status, and ask before proceeding when needed; do NOT modify checklist files or markers
   - `checklists/requirements.md` is the built-in spec-quality checklist maintained by `__SPECKIT_COMMAND_SPECIFY__` and `__SPECKIT_COMMAND_CLARIFY__`; custom checklists generated by `__SPECKIT_COMMAND_CHECKLIST__` are reviewer-owned requirements-quality review artifacts
   - For custom checklists, `[x]` means the reviewer determined the requirements-quality criterion is satisfied; it does NOT mean implementation work is complete
   - Scan all checklist files in the checklists/ directory
   - For each checklist, count:
     - Total items: All lines matching `- [ ]` or `- [X]` or `- [x]`
     - Checked items: Lines matching `- [X]` or `- [x]`
     - Unchecked items: Lines matching `- [ ]`
   - Create a status table:

     ```text
     | Checklist | Total | Checked | Unchecked | Status |
     |-----------|-------|---------|-----------|--------|
     | ux.md     | 12    | 12      | 0         | ✓ PASS |
     | test.md   | 8     | 5       | 3         | ✗ FAIL |
     | security.md | 6   | 6       | 0         | ✓ PASS |
     ```

   - Calculate overall status:
     - **PASS**: All checklists have 0 unchecked items
     - **FAIL**: One or more checklists have unchecked items

   - **If any checklist has unchecked items**:
     - Display the table with unchecked item counts
     - **STOP** and ask: "Some checklists have unchecked items. Do you want to proceed with implementation anyway? (yes/no)"
     - Wait for user response before continuing
     - If user says "no" or "wait" or "stop", halt execution
     - If user says "yes" or "proceed" or "continue", proceed to step 3

   - **If all checklists are checked**:
     - Display the table showing all checklists passed
     - Automatically proceed to step 3

3. Load and analyze the implementation context:
   - **REQUIRED**: Read tasks.md for the complete task list and execution plan
   - **REQUIRED**: Read plan.md for tech stack, architecture, and file structure
   - **IF EXISTS**: Read data-model.md for entities and relationships
   - **IF EXISTS**: Read contracts/ for API specifications and test requirements
   - **IF EXISTS**: Read research.md for technical decisions and constraints
   - **IF EXISTS**: Read /memory/constitution.md for governance constraints
   - **IF EXISTS**: Read quickstart.md for integration scenarios

4. **Project Setup Verification**:
   - **REQUIRED**: Create/verify ignore files based on actual project setup:

   **Detection & Creation Logic**:
   - Check if the following command succeeds to determine if the repository is a git repo (create/verify .gitignore if so):

     ```sh
     git rev-parse --git-dir 2>/dev/null
     ```

   - Check if Dockerfile* exists or Docker in plan.md → create/verify .dockerignore
   - Check if .eslintrc* exists → create/verify .eslintignore
   - Check if eslint.config.* exists → ensure the config's `ignores` entries cover required patterns
   - Check if .prettierrc* exists → create/verify .prettierignore
   - Check if .npmrc or package.json exists → create/verify .npmignore (if publishing)
   - Check if terraform files (*.tf) exist → create/verify .terraformignore
   - Check if .helmignore needed (helm charts present) → create/verify .helmignore

   **If ignore file already exists**: Verify it contains essential patterns, append missing critical patterns only
   **If ignore file missing**: Create with full pattern set for detected technology

   **Common Patterns by Technology** (from plan.md tech stack):
   - **Node.js/JavaScript/TypeScript**: `node_modules/`, `dist/`, `build/`, `*.log`, `.env*`
   - **Python**: `__pycache__/`, `*.pyc`, `.venv/`, `venv/`, `dist/`, `*.egg-info/`
   - **Java**: `target/`, `*.class`, `*.jar`, `.gradle/`, `build/`
   - **C#/.NET**: `bin/`, `obj/`, `*.user`, `*.suo`, `packages/`
   - **Go**: `*.exe`, `*.test`, `vendor/`, `*.out`
   - **Ruby**: `.bundle/`, `log/`, `tmp/`, `*.gem`, `vendor/bundle/`
   - **PHP**: `vendor/`, `*.log`, `*.cache`, `*.env`
   - **Rust**: `target/`, `debug/`, `release/`, `*.rs.bk`, `*.rlib`, `*.prof*`, `.idea/`, `*.log`, `.env*`
   - **Kotlin**: `build/`, `out/`, `.gradle/`, `.idea/`, `*.class`, `*.jar`, `*.iml`, `*.log`, `.env*`
   - **C++**: `build/`, `bin/`, `obj/`, `out/`, `*.o`, `*.so`, `*.a`, `*.exe`, `*.dll`, `.idea/`, `*.log`, `.env*`
   - **C**: `build/`, `bin/`, `obj/`, `out/`, `*.o`, `*.a`, `*.so`, `*.exe`, `*.dll`, `autom4te.cache/`, `config.status`, `config.log`, `.idea/`, `*.log`, `.env*`
   - **Swift**: `.build/`, `DerivedData/`, `*.swiftpm/`, `Packages/`
   - **R**: `.Rproj.user/`, `.Rhistory`, `.RData`, `.Ruserdata`, `*.Rproj`, `packrat/`, `renv/`
   - **Universal**: `.DS_Store`, `Thumbs.db`, `*.tmp`, `*.swp`, `.vscode/`, `.idea/`

   **Tool-Specific Patterns**:
   - **Docker**: `node_modules/`, `.git/`, `Dockerfile*`, `.dockerignore`, `*.log*`, `.env*`, `coverage/`
   - **ESLint**: `node_modules/`, `dist/`, `build/`, `coverage/`, `*.min.js`
   - **Prettier**: `node_modules/`, `dist/`, `build/`, `coverage/`, `package-lock.json`, `yarn.lock`, `pnpm-lock.yaml`
   - **Terraform**: `.terraform/`, `*.tfstate*`, `*.tfvars`, `.terraform.lock.hcl`
   - **Kubernetes/k8s**: `*.secret.yaml`, `secrets/`, `.kube/`, `kubeconfig*`, `*.key`, `*.crt`

5. Parse tasks.md structure and extract:
   - **Task phases**: Setup, Tests, Core, Integration, Polish
   - **Task dependencies**: Sequential vs parallel execution rules
   - **Task details**: ID, description, file paths, parallel markers [P]
   - **Execution flow**: Order and dependency requirements

6. Execute implementation following the task plan:
   - **Phase-by-phase execution**: Complete each phase before moving to the next
   - **Respect dependencies**: Run sequential tasks in order, parallel tasks [P] can run together
   - **Follow TDD approach**: Execute test tasks before their corresponding implementation tasks
   - **File-based coordination**: Tasks affecting the same files must run sequentially
   - **Validation checkpoints**: Verify each phase completion before proceeding

7. Implementation execution rules:
   - **Setup first**: Initialize project structure, dependencies, configuration
   - **Tests before code**: If you need to write tests for contracts, entities, and integration scenarios
   - **Core development**: Implement models, services, CLI commands, endpoints
   - **Integration work**: Database connections, middleware, logging, external services
   - **Polish and validation**: Unit tests, performance optimization, documentation

8. Progress tracking and error handling:
   - Report progress after each completed task
   - Halt execution if any non-parallel task fails
   - For parallel tasks [P], continue with successful tasks, report failed ones
   - Provide clear error messages with context for debugging
   - Suggest next steps if implementation cannot proceed
   - **IMPORTANT** For completed tasks, make sure to mark the task off as [X] in the tasks file.

9. Completion validation:
   - Verify all required tasks are completed
   - Check that implemented features match the original specification
   - Validate that tests pass and coverage meets requirements
   - Confirm the implementation follows the technical plan

Note: This command assumes a complete task breakdown exists in tasks.md. If tasks are incomplete or missing, suggest running `__SPECKIT_COMMAND_TASKS__` first to regenerate the task list.

## Mandatory Post-Execution Hooks

**You MUST complete this section before reporting completion to the user.**

Check if `.specify/extensions.yml` exists in the project root.
- If it does not exist, or no hooks are registered under `hooks.after_implement`, skip to the Completion Report.
- If it exists, read it and look for entries under the `hooks.after_implement` key.
- If the YAML cannot be parsed or is invalid, do not skip silently: tell the user that `.specify/extensions.yml` could not be read (include the parser error) and that no hooks were checked, including any mandatory (`optional: false`) hooks registered there, then continue to the Completion Report.
- Filter out hooks where `enabled` is explicitly `false`. Treat hooks without an `enabled` field as enabled by default.
- For each remaining hook, do **not** attempt to interpret or evaluate hook `condition` expressions:
  - If the hook has no `condition` field, or it is null/empty, treat the hook as executable
  - If the hook defines a non-empty `condition`, skip the hook and leave condition evaluation to the HookExecutor implementation
- For each executable hook, output the following based on its `optional` flag:
  - **Mandatory hook** (`optional: false`) — **You MUST emit `EXECUTE_COMMAND:` for each mandatory hook**:
    ```
    ## Extension Hooks

    **Automatic Hook**: {extension}
    Executing: `/{command}`
    EXECUTE_COMMAND: {command}
    ```
    After emitting the block above you MUST actually invoke the hook and wait for it to finish before continuing. Run it the same way you would run the command yourself in this agent/session (the invocation may differ from the literal `{command}` id shown above, e.g. a skills-mode agent runs it as `/skill:speckit-...` or `$speckit-...`). Emitting the block alone does not run the hook.
  - **Optional hook** (`optional: true`):
    ```
    ## Extension Hooks

    **Optional Hook**: {extension}
    Command: `/{command}`
    Description: {description}

    Prompt: {prompt}
    To execute: `/{command}`
    ```

## Completion Report

Report final status with summary of completed work.

## Done When

- [ ] All tasks in tasks.md completed and marked `[X]`
- [ ] Implementation validated against specification, plan, and test coverage
- [ ] Extension hooks dispatched or skipped according to the rules in Mandatory Post-Execution Hooks above
- [ ] Completion reported to user with summary of completed work


===== ARQUIVO: templates/commands/plan.md =====
---
description: Execute the implementation planning workflow using the plan template to generate design artifacts.
handoffs:
  - label: Create Tasks
    agent: speckit.tasks
    prompt: Break the plan into tasks
    send: true
  - label: Create Checklist
    agent: speckit.checklist
    prompt: Create a checklist for the following domain...
scripts:
  sh: scripts/bash/setup-plan.sh --json
  ps: scripts/powershell/setup-plan.ps1 -Json
  py: scripts/python/setup_plan.py --json
---

## User Input

```text
$ARGUMENTS
```

You **MUST** consider the user input before proceeding (if not empty).

## Pre-Execution Checks

**Check for extension hooks (before planning)**:
- Check if `.specify/extensions.yml` exists in the project root.
- If it exists, read it and look for entries under the `hooks.before_plan` key
- If the YAML cannot be parsed or is invalid, do not skip silently: tell the user that `.specify/extensions.yml` could not be read (include the parser error) and that no hooks were checked, including any mandatory (`optional: false`) hooks registered there, then continue normally
- Filter out hooks where `enabled` is explicitly `false`. Treat hooks without an `enabled` field as enabled by default.
- For each remaining hook, do **not** attempt to interpret or evaluate hook `condition` expressions:
  - If the hook has no `condition` field, or it is null/empty, treat the hook as executable
  - If the hook defines a non-empty `condition`, skip the hook and leave condition evaluation to the HookExecutor implementation
- For each executable hook, output the following based on its `optional` flag:
  - **Optional hook** (`optional: true`):
    ```
    ## Extension Hooks

    **Optional Pre-Hook**: {extension}
    Command: `/{command}`
    Description: {description}

    Prompt: {prompt}
    To execute: `/{command}`
    ```
  - **Mandatory hook** (`optional: false`):
    ```
    ## Extension Hooks

    **Automatic Pre-Hook**: {extension}
    Executing: `/{command}`
    EXECUTE_COMMAND: {command}

    Wait for the result of the hook command before proceeding to the Outline.
    ```
    After emitting the block above you MUST actually invoke the hook and wait for it to finish before continuing. Run it the same way you would run the command yourself in this agent/session (the invocation may differ from the literal `{command}` id shown above, e.g. a skills-mode agent runs it as `/skill:speckit-...` or `$speckit-...`). Emitting the block alone does not run the hook.
- If no hooks are registered or `.specify/extensions.yml` does not exist, skip silently

## Outline

1. **Setup**: Run `{SCRIPT}` from repo root and parse JSON for FEATURE_SPEC, IMPL_PLAN, FEATURE_DIR, BRANCH. For single quotes in args like "I'm Groot", use escape syntax: e.g 'I'\''m Groot' (or double-quote if possible: "I'm Groot").

2. **Load context**: Read FEATURE_SPEC and `/memory/constitution.md`. Load IMPL_PLAN template (already copied).

3. **Execute plan workflow**: Follow the structure in IMPL_PLAN template to:
   - Fill Technical Context (mark unknowns as "NEEDS CLARIFICATION")
   - Fill Constitution Check section from constitution
   - Evaluate gates (ERROR if violations unjustified)
   - Phase 0: Generate research.md (resolve all NEEDS CLARIFICATION)
   - Phase 1: Generate data-model.md, contracts/, quickstart.md
   - Re-evaluate Constitution Check post-design

## Mandatory Post-Execution Hooks

**You MUST complete this section before reporting completion to the user.**

Check if `.specify/extensions.yml` exists in the project root.
- If it does not exist, or no hooks are registered under `hooks.after_plan`, skip to the Completion Report.
- If it exists, read it and look for entries under the `hooks.after_plan` key.
- If the YAML cannot be parsed or is invalid, do not skip silently: tell the user that `.specify/extensions.yml` could not be read (include the parser error) and that no hooks were checked, including any mandatory (`optional: false`) hooks registered there, then continue to the Completion Report.
- Filter out hooks where `enabled` is explicitly `false`. Treat hooks without an `enabled` field as enabled by default.
- For each remaining hook, do **not** attempt to interpret or evaluate hook `condition` expressions:
  - If the hook has no `condition` field, or it is null/empty, treat the hook as executable
  - If the hook defines a non-empty `condition`, skip the hook and leave condition evaluation to the HookExecutor implementation
- For each executable hook, output the following based on its `optional` flag:
  - **Mandatory hook** (`optional: false`) — **You MUST emit `EXECUTE_COMMAND:` for each mandatory hook**:
    ```
    ## Extension Hooks

    **Automatic Hook**: {extension}
    Executing: `/{command}`
    EXECUTE_COMMAND: {command}
    ```
    After emitting the block above you MUST actually invoke the hook and wait for it to finish before continuing. Run it the same way you would run the command yourself in this agent/session (the invocation may differ from the literal `{command}` id shown above, e.g. a skills-mode agent runs it as `/skill:speckit-...` or `$speckit-...`). Emitting the block alone does not run the hook.
  - **Optional hook** (`optional: true`):
    ```
    ## Extension Hooks

    **Optional Hook**: {extension}
    Command: `/{command}`
    Description: {description}

    Prompt: {prompt}
    To execute: `/{command}`
    ```

## Completion Report

Command ends after Phase 1 design. Report branch, IMPL_PLAN path, and generated artifacts.

## Phases

### Phase 0: Outline & Research

1. **Extract unknowns from Technical Context** above:
   - For each NEEDS CLARIFICATION → research task
   - For each dependency → best practices task
   - For each integration → patterns task

2. **Generate and dispatch research agents**:

   ```text
   For each unknown in Technical Context:
     Task: "Research {unknown} for {feature context}"
   For each technology choice:
     Task: "Find best practices for {tech} in {domain}"
   ```

3. **Consolidate findings** in `research.md` using format:
   - Decision: [what was chosen]
   - Rationale: [why chosen]
   - Alternatives considered: [what else evaluated]

**Output**: research.md with all NEEDS CLARIFICATION resolved

### Phase 1: Design & Contracts

**Prerequisites:** `research.md` complete

1. **Extract entities from feature spec** → `data-model.md`:
   - Entity name, fields, relationships
   - Validation rules from requirements
   - State transitions if applicable

2. **Define interface contracts** (if project has external interfaces) → `/contracts/`:
   - Identify what interfaces the project exposes to users or other systems
   - Document the contract format appropriate for the project type
   - Examples: public APIs for libraries, command schemas for CLI tools, endpoints for web services, grammars for parsers, UI contracts for applications
   - Skip if project is purely internal (build scripts, one-off tools, etc.)

3. **Create quickstart validation guide** → `quickstart.md`:
   - Document runnable validation scenarios that prove the feature works end-to-end
   - Include prerequisites, setup commands, test/run commands, and expected outcomes
   - Use links or references to contracts and data model details instead of duplicating them
   - Do not include full implementation code, model/service/controller bodies, migrations, or complete test suites
   - Keep this artifact as a validation/run guide; implementation details belong in `tasks.md` and the implementation phase

**Output**: data-model.md, /contracts/*, quickstart.md

## Key rules

- Use absolute paths for filesystem operations; use project-relative paths for references in documentation
- ERROR on gate failures or unresolved clarifications

## Done When

- [ ] Plan workflow executed and design artifacts generated
- [ ] Extension hooks dispatched or skipped according to the rules in Mandatory Post-Execution Hooks above
- [ ] Completion reported to user with branch, plan path, and generated artifacts


===== ARQUIVO: templates/commands/specify.md =====
---
description: Create or update the feature specification from a natural language feature description.
handoffs:
  - label: Build Technical Plan
    agent: speckit.plan
    prompt: Create a plan for the spec. I am building with...
  - label: Clarify Spec Requirements
    agent: speckit.clarify
    prompt: Clarify specification requirements
    send: true
scripts:
  sh: scripts/bash/resolve-template.sh spec-template --json
  ps: scripts/powershell/resolve-template.ps1 spec-template -Json
  py: scripts/python/resolve_template.py spec-template --json
---

## User Input

```text
$ARGUMENTS
```

You **MUST** consider the user input before proceeding (if not empty).

## Pre-Execution Checks

**Check for extension hooks (before specification)**:
- Check if `.specify/extensions.yml` exists in the project root.
- If it exists, read it and look for entries under the `hooks.before_specify` key
- If the YAML cannot be parsed or is invalid, do not skip silently: tell the user that `.specify/extensions.yml` could not be read (include the parser error) and that no hooks were checked, including any mandatory (`optional: false`) hooks registered there, then continue normally
- Filter out hooks where `enabled` is explicitly `false`. Treat hooks without an `enabled` field as enabled by default.
- For each remaining hook, do **not** attempt to interpret or evaluate hook `condition` expressions:
  - If the hook has no `condition` field, or it is null/empty, treat the hook as executable
  - If the hook defines a non-empty `condition`, skip the hook and leave condition evaluation to the HookExecutor implementation
- For each executable hook, output the following based on its `optional` flag:
  - **Optional hook** (`optional: true`):
    ```
    ## Extension Hooks

    **Optional Pre-Hook**: {extension}
    Command: `/{command}`
    Description: {description}

    Prompt: {prompt}
    To execute: `/{command}`
    ```
  - **Mandatory hook** (`optional: false`):
    ```
    ## Extension Hooks

    **Automatic Pre-Hook**: {extension}
    Executing: `/{command}`
    EXECUTE_COMMAND: {command}

    Wait for the result of the hook command before proceeding to the Outline.
    ```
    After emitting the block above you MUST actually invoke the hook and wait for it to finish before continuing. Run it the same way you would run the command yourself in this agent/session (the invocation may differ from the literal `{command}` id shown above, e.g. a skills-mode agent runs it as `/skill:speckit-...` or `$speckit-...`). Emitting the block alone does not run the hook.
- If no hooks are registered or `.specify/extensions.yml` does not exist, skip silently

## Outline

The text the user typed after `__SPECKIT_COMMAND_SPECIFY__` in the triggering message **is** the feature description. Assume you always have it available in this conversation even if `{ARGS}` appears literally below. Do not ask the user to repeat it unless they provided an empty command.

Given that feature description, do this:

1. **Generate a concise short name** (2-4 words) for the feature:
   - Analyze the feature description and extract the most meaningful keywords
   - Create a 2-4 word short name that captures the essence of the feature
   - Use action-noun format when possible (e.g., "add-user-auth", "fix-payment-bug")
   - Preserve technical terms and acronyms (OAuth2, API, JWT, etc.)
   - Keep it concise but descriptive enough to understand the feature at a glance
   - Examples:
     - "I want to add user authentication" → "user-auth"
     - "Implement OAuth2 integration for the API" → "oauth2-api-integration"
     - "Create a dashboard for analytics" → "analytics-dashboard"
     - "Fix payment processing timeout bug" → "fix-payment-timeout"

2. **Branch creation** (optional, via hook):

   If a `before_specify` hook ran successfully in the Pre-Execution Checks above, it will have created/switched to a git branch and output JSON containing `BRANCH_NAME` and `FEATURE_NUM`. Note these values for reference, but the branch name does **not** dictate the spec directory name.

   If the user explicitly provided `GIT_BRANCH_NAME`, pass it through to the hook so the branch script uses the exact value as the branch name (bypassing all prefix/suffix generation).

3. **Create the spec feature directory**:

   Specs live under the default `specs/` directory unless the user explicitly provides `SPECIFY_FEATURE_DIRECTORY`.

   **Resolution order for `SPECIFY_FEATURE_DIRECTORY`**:
   1. If the user explicitly provided `SPECIFY_FEATURE_DIRECTORY` (e.g., via environment variable, argument, or configuration), use it as-is
   2. Otherwise, auto-generate it under `specs/`:
      - Check `.specify/init-options.json` for `feature_numbering` (preferred) or `branch_numbering` (deprecated, migration only — will be removed in a future release)
      - If `"timestamp"`: prefix is `YYYYMMDD-HHMMSS` (current timestamp)
      - If `"sequential"` or absent: prefix is `NNN` (next available 3-digit number after scanning existing directories in `specs/`)
      - Construct the directory name: `<prefix>-<short-name>` (e.g., `003-user-auth` or `20260319-143022-user-auth`)
      - Set `SPECIFY_FEATURE_DIRECTORY` to `specs/<directory-name>`
      - If `branch_numbering` was used (and `feature_numbering` was absent), emit a one-line warning: "⚠️ `branch_numbering` in init-options.json is deprecated. Rename to `feature_numbering`."

   **Create the directory and spec file**:
   - Run `{SCRIPT}` from the repository root and parse `TEMPLATE_CONTENT` as the active `spec-template`. The shared resolver composes project overrides, preset layers, and extension layers over the core template, including `append`, `prepend`, and `wrap` strategies. If it fails, stop and report the resolution error; do not continue with only one contributing template layer.
   - `mkdir -p SPECIFY_FEATURE_DIRECTORY`
   - Write `TEMPLATE_CONTENT` to `SPECIFY_FEATURE_DIRECTORY/spec.md` as the starting point. Do not copy a template file from disk instead: when a preset composes `spec-template`, no single file holds the full template.
   - Set `SPEC_FILE` to `SPECIFY_FEATURE_DIRECTORY/spec.md`
   - Persist the resolved path to `.specify/feature.json`:
     ```json
     {
       "feature_directory": "<resolved feature dir>"
     }
     ```
     Write the actual resolved directory path value (for example, `specs/003-user-auth`), not the literal string `SPECIFY_FEATURE_DIRECTORY`.
     This allows downstream commands (`__SPECKIT_COMMAND_PLAN__`, `__SPECKIT_COMMAND_TASKS__`, etc.) to locate the feature directory without relying on git branch name conventions.

   **IMPORTANT**:
   - You must only create one feature per `__SPECKIT_COMMAND_SPECIFY__` invocation
   - The spec directory name and the git branch name are independent — they may be the same but that is the user's choice
   - The spec directory and file are always created by this command, never by the hook

4. Use `TEMPLATE_CONTENT` to understand required sections.

5. **IF EXISTS**: Load `/memory/constitution.md` for project principles and governance constraints.

6. Follow this execution flow:
    1. Parse user description from arguments
       If empty: ERROR "No feature description provided"
    2. Extract key concepts from description
       Identify: actors, actions, data, constraints
    3. For unclear aspects:
       - Make informed guesses based on context and industry standards
       - Only mark with [NEEDS CLARIFICATION: specific question] if:
         - The choice significantly impacts feature scope or user experience
         - Multiple reasonable interpretations exist with different implications
         - No reasonable default exists
       - **LIMIT: Maximum 3 [NEEDS CLARIFICATION] markers total**
       - Prioritize clarifications by impact: scope > security/privacy > user experience > technical details
    4. Fill User Scenarios & Testing section
       If no clear user flow: ERROR "Cannot determine user scenarios"
    5. Generate Functional Requirements
       Each requirement must be testable
       Use reasonable defaults for unspecified details (document assumptions in Assumptions section)
    6. Define Success Criteria
       Create measurable, technology-agnostic outcomes
       Include both quantitative metrics (time, performance, volume) and qualitative measures (user satisfaction, task completion)
       Each criterion must be verifiable without implementation details
    7. Identify Key Entities (if data involved)
    8. Return: SUCCESS (spec ready for planning)

7. Write the specification to SPEC_FILE using the template structure, replacing placeholders with concrete details derived from the feature description (arguments) while preserving section order and headings.

8. **Specification Quality Validation**: After writing the initial spec, validate it against quality criteria:

   a. **Create Spec Quality Checklist**: Generate a checklist file at `SPECIFY_FEATURE_DIRECTORY/checklists/requirements.md` using the checklist template structure with these validation items:

      ```markdown
      # Specification Quality Checklist: [FEATURE NAME]

      **Purpose**: Validate specification completeness and quality before proceeding to planning
      **Created**: [DATE]
      **Feature**: [Link to spec.md]

      ## Content Quality

      - [ ] No implementation details (languages, frameworks, APIs)
      - [ ] Focused on user value and business needs
      - [ ] Written for non-technical stakeholders
      - [ ] All mandatory sections completed

      ## Requirement Completeness

      - [ ] No [NEEDS CLARIFICATION] markers remain
      - [ ] Requirements are testable and unambiguous
      - [ ] Success criteria are measurable
      - [ ] Success criteria are technology-agnostic (no implementation details)
      - [ ] All acceptance scenarios are defined
      - [ ] Edge cases are identified
      - [ ] Scope is clearly bounded
      - [ ] Dependencies and assumptions identified

      ## Feature Readiness

      - [ ] All functional requirements have clear acceptance criteria
      - [ ] User scenarios cover primary flows
      - [ ] Feature meets measurable outcomes defined in Success Criteria
      - [ ] No implementation details leak into specification

      ## Notes

      - Items marked incomplete require spec updates before `__SPECKIT_COMMAND_CLARIFY__` or `__SPECKIT_COMMAND_PLAN__`
      ```

   b. **Run Validation Check**: Review the spec against each checklist item:
      - For each item, determine if it passes or fails
      - Document specific issues found (quote relevant spec sections)

   c. **Handle Validation Results**:

      - **If all items pass**: Mark checklist complete and proceed to the Mandatory Post-Execution Hooks section

      - **If items fail (excluding [NEEDS CLARIFICATION])**:
        1. List the failing items and specific issues
        2. Update the spec to address each issue
        3. Re-run validation until all items pass (max 3 iterations)
        4. If still failing after 3 iterations, document remaining issues in checklist notes and warn user

      - **If [NEEDS CLARIFICATION] markers remain**:
        1. Extract all [NEEDS CLARIFICATION: ...] markers from the spec
        2. **LIMIT CHECK**: If more than 3 markers exist, keep only the 3 most critical (by scope/security/UX impact) and make informed guesses for the rest
        3. For each clarification needed (max 3), present options to user in this format:

           ```markdown
           ## Question [N]: [Topic]

           **Context**: [Quote relevant spec section]

           **What we need to know**: [Specific question from NEEDS CLARIFICATION marker]

           **Suggested Answers**:

           | Option | Answer | Implications |
           |--------|--------|--------------|
           | A      | [First suggested answer] | [What this means for the feature] |
           | B      | [Second suggested answer] | [What this means for the feature] |
           | C      | [Third suggested answer] | [What this means for the feature] |
           | Custom | Provide your own answer | [Explain how to provide custom input] |

           **Your choice**: _[Wait for user response]_
           ```

        4. **CRITICAL - Table Formatting**: Ensure markdown tables are properly formatted:
           - Use consistent spacing with pipes aligned
           - Each cell should have spaces around content: `| Content |` not `|Content|`
           - Header separator must have at least 3 dashes: `|--------|`
           - Test that the table renders correctly in markdown preview
        5. Number questions sequentially (Q1, Q2, Q3 - max 3 total)
        6. Present all questions together before waiting for responses
        7. Wait for user to respond with their choices for all questions (e.g., "Q1: A, Q2: Custom - [details], Q3: B")
        8. Update the spec by replacing each [NEEDS CLARIFICATION] marker with the user's selected or provided answer
        9. Re-run validation after all clarifications are resolved

   d. **Update Checklist**: After each validation iteration, update the checklist file with current pass/fail status

## Mandatory Post-Execution Hooks

**You MUST complete this section before reporting completion to the user.**

Check if `.specify/extensions.yml` exists in the project root.
- If it does not exist, or no hooks are registered under `hooks.after_specify`, skip to the Completion Report.
- If it exists, read it and look for entries under the `hooks.after_specify` key.
- If the YAML cannot be parsed or is invalid, do not skip silently: tell the user that `.specify/extensions.yml` could not be read (include the parser error) and that no hooks were checked, including any mandatory (`optional: false`) hooks registered there, then continue to the Completion Report.
- Filter out hooks where `enabled` is explicitly `false`. Treat hooks without an `enabled` field as enabled by default.
- For each remaining hook, do **not** attempt to interpret or evaluate hook `condition` expressions:
  - If the hook has no `condition` field, or it is null/empty, treat the hook as executable
  - If the hook defines a non-empty `condition`, skip the hook and leave condition evaluation to the HookExecutor implementation
- For each executable hook, output the following based on its `optional` flag:
  - **Mandatory hook** (`optional: false`) — **You MUST emit `EXECUTE_COMMAND:` for each mandatory hook**:
    ```
    ## Extension Hooks

    **Automatic Hook**: {extension}
    Executing: `/{command}`
    EXECUTE_COMMAND: {command}
    ```
    After emitting the block above you MUST actually invoke the hook and wait for it to finish before continuing. Run it the same way you would run the command yourself in this agent/session (the invocation may differ from the literal `{command}` id shown above, e.g. a skills-mode agent runs it as `/skill:speckit-...` or `$speckit-...`). Emitting the block alone does not run the hook.
  - **Optional hook** (`optional: true`):
    ```
    ## Extension Hooks

    **Optional Hook**: {extension}
    Command: `/{command}`
    Description: {description}

    Prompt: {prompt}
    To execute: `/{command}`
    ```

## Completion Report

Report completion to the user with:
- `SPECIFY_FEATURE_DIRECTORY` — the feature directory path
- `SPEC_FILE` — the spec file path
- Checklist results summary
- Readiness for the next phase (`__SPECKIT_COMMAND_CLARIFY__` or `__SPECKIT_COMMAND_PLAN__`)

**NOTE:** Branch creation is handled by the `before_specify` hook (git extension). Spec directory and file creation are always handled by this core command.

## Quick Guidelines

- Focus on **WHAT** users need and **WHY**.
- Avoid HOW to implement (no tech stack, APIs, code structure).
- Written for business stakeholders, not developers.
- DO NOT create any checklists that are embedded in the spec. That will be a separate command.

### Section Requirements

- **Mandatory sections**: Must be completed for every feature
- **Optional sections**: Include only when relevant to the feature
- When a section doesn't apply, remove it entirely (don't leave as "N/A")

### For AI Generation

When creating this spec from a user prompt:

1. **Make informed guesses**: Use context, industry standards, and common patterns to fill gaps
2. **Document assumptions**: Record reasonable defaults in the Assumptions section
3. **Limit clarifications**: Maximum 3 [NEEDS CLARIFICATION] markers - use only for critical decisions that:
   - Significantly impact feature scope or user experience
   - Have multiple reasonable interpretations with different implications
   - Lack any reasonable default
4. **Prioritize clarifications**: scope > security/privacy > user experience > technical details
5. **Think like a tester**: Every vague requirement should fail the "testable and unambiguous" checklist item
6. **Common areas needing clarification** (only if no reasonable default exists):
   - Feature scope and boundaries (include/exclude specific use cases)
   - User types and permissions (if multiple conflicting interpretations possible)
   - Security/compliance requirements (when legally/financially significant)

**Examples of reasonable defaults** (don't ask about these):

- Data retention: Industry-standard practices for the domain
- Performance targets: Standard web/mobile app expectations unless specified
- Error handling: User-friendly messages with appropriate fallbacks
- Authentication method: Standard session-based or OAuth2 for web apps
- Integration patterns: Use project-appropriate patterns (REST/GraphQL for web services, function calls for libraries, CLI args for tools, etc.)

### Success Criteria Guidelines

Success criteria must be:

1. **Measurable**: Include specific metrics (time, percentage, count, rate)
2. **Technology-agnostic**: No mention of frameworks, languages, databases, or tools
3. **User-focused**: Describe outcomes from user/business perspective, not system internals
4. **Verifiable**: Can be tested/validated without knowing implementation details

**Good examples**:

- "Users can complete checkout in under 3 minutes"
- "System supports 10,000 concurrent users"
- "95% of searches return results in under 1 second"
- "Task completion rate improves by 40%"

**Bad examples** (implementation-focused):

- "API response time is under 200ms" (too technical, use "Users see results instantly")
- "Database can handle 1000 TPS" (implementation detail, use user-facing metric)
- "React components render efficiently" (framework-specific)
- "Redis cache hit rate above 80%" (technology-specific)

## Done When

- [ ] Specification written to `SPEC_FILE` and validated against quality checklist
- [ ] Extension hooks dispatched or skipped according to the rules in Mandatory Post-Execution Hooks above
- [ ] Completion reported to user with feature directory, spec file path, and checklist results


===== ARQUIVO: templates/commands/tasks.md =====
---
description: Generate an actionable, dependency-ordered tasks.md for the feature based on available design artifacts.
handoffs:
  - label: Analyze For Consistency
    agent: speckit.analyze
    prompt: Run a project analysis for consistency
    send: true
  - label: Implement Project
    agent: speckit.implement
    prompt: Start the implementation in phases
    send: true
scripts:
  sh: scripts/bash/setup-tasks.sh --json
  ps: scripts/powershell/setup-tasks.ps1 -Json
  py: scripts/python/setup_tasks.py --json
---

## User Input

```text
$ARGUMENTS
```

You **MUST** consider the user input before proceeding (if not empty).

## Pre-Execution Checks

**Check for extension hooks (before tasks generation)**:
- Check if `.specify/extensions.yml` exists in the project root.
- If it exists, read it and look for entries under the `hooks.before_tasks` key
- If the YAML cannot be parsed or is invalid, do not skip silently: tell the user that `.specify/extensions.yml` could not be read (include the parser error) and that no hooks were checked, including any mandatory (`optional: false`) hooks registered there, then continue normally
- Filter out hooks where `enabled` is explicitly `false`. Treat hooks without an `enabled` field as enabled by default.
- For each remaining hook, do **not** attempt to interpret or evaluate hook `condition` expressions:
  - If the hook has no `condition` field, or it is null/empty, treat the hook as executable
  - If the hook defines a non-empty `condition`, skip the hook and leave condition evaluation to the HookExecutor implementation
- For each executable hook, output the following based on its `optional` flag:
  - **Optional hook** (`optional: true`):
    ```
    ## Extension Hooks

    **Optional Pre-Hook**: {extension}
    Command: `/{command}`
    Description: {description}

    Prompt: {prompt}
    To execute: `/{command}`
    ```
  - **Mandatory hook** (`optional: false`):
    ```
    ## Extension Hooks

    **Automatic Pre-Hook**: {extension}
    Executing: `/{command}`
    EXECUTE_COMMAND: {command}

    Wait for the result of the hook command before proceeding to the Outline.
    ```
    After emitting the block above you MUST actually invoke the hook and wait for it to finish before continuing. Run it the same way you would run the command yourself in this agent/session (the invocation may differ from the literal `{command}` id shown above, e.g. a skills-mode agent runs it as `/skill:speckit-...` or `$speckit-...`). Emitting the block alone does not run the hook.
- If no hooks are registered or `.specify/extensions.yml` does not exist, skip silently

## Outline

1. **Setup**: Run `{SCRIPT}` from repo root and parse FEATURE_DIR, TASKS_TEMPLATE_CONTENT, TASKS_TEMPLATE, and AVAILABLE_DOCS list. `FEATURE_DIR` and `TASKS_TEMPLATE` must be absolute paths when provided. `AVAILABLE_DOCS` is a list of document names/relative paths available under `FEATURE_DIR` (for example `research.md` or `contracts/`). For single quotes in args like "I'm Groot", use escape syntax: e.g 'I'\''m Groot' (or double-quote if possible: "I'm Groot").

2. **Load design documents**: Read from FEATURE_DIR:
   - **Required**: plan.md (tech stack, libraries, structure), spec.md (user stories with priorities)
   - **Optional**: data-model.md (entities), contracts/ (interface contracts), research.md (decisions), quickstart.md (test scenarios)
   - **IF EXISTS**: Load `/memory/constitution.md` for project principles and governance constraints
   - Note: Not all projects have all documents. Generate tasks based on what's available.

3. **Execute task generation workflow**:
   - Load plan.md and extract tech stack, libraries, project structure
   - Load spec.md and extract user stories with their priorities (P1, P2, P3, etc.)
   - If data-model.md exists: Extract entities and constrained fields, including constraints encoded in field types, and map to user stories
   - If contracts/ exists: Map interface contracts to user stories
   - If research.md exists: Extract decisions for setup tasks
   - Generate tasks organized by user story (see Task Generation Rules below)
   - Generate dependency graph showing user story completion order
   - Create parallel execution examples per user story
   - Validate task completeness (each user story has all needed tasks, independently testable)
   - If data-model.md has constrained fields: Verify every constrained field has an explicit, resolving citation to `data-model.md` and its `Entity.field` in at least one implementing task; correct missing or unresolved citations before returning tasks.md

4. **Generate tasks.md**: Use TASKS_TEMPLATE_CONTENT (from the JSON output above) as the structure. For compatibility with older setup scripts that omit TASKS_TEMPLATE_CONTENT, read TASKS_TEMPLATE instead. Fill with:
   - Correct feature name from plan.md
   - Phase 1: Setup tasks (project initialization)
   - Phase 2: Foundational tasks (blocking prerequisites for all user stories)
   - Phase 3+: One phase per user story (in priority order from spec.md)
   - Each phase includes: story goal, independent test criteria, tests (if requested), implementation tasks
   - Final Phase: Polish & cross-cutting concerns
   - All tasks must follow the strict checklist format (see Task Generation Rules below)
   - Clear file paths for each task
   - Dependencies section showing story completion order
   - Parallel execution examples per story
   - Implementation strategy section (MVP first, incremental delivery)

## Mandatory Post-Execution Hooks

**You MUST complete this section before reporting completion to the user.**

Check if `.specify/extensions.yml` exists in the project root.
- If it does not exist, or no hooks are registered under `hooks.after_tasks`, skip to the Completion Report.
- If it exists, read it and look for entries under the `hooks.after_tasks` key.
- If the YAML cannot be parsed or is invalid, do not skip silently: tell the user that `.specify/extensions.yml` could not be read (include the parser error) and that no hooks were checked, including any mandatory (`optional: false`) hooks registered there, then continue to the Completion Report.
- Filter out hooks where `enabled` is explicitly `false`. Treat hooks without an `enabled` field as enabled by default.
- For each remaining hook, do **not** attempt to interpret or evaluate hook `condition` expressions:
  - If the hook has no `condition` field, or it is null/empty, treat the hook as executable
  - If the hook defines a non-empty `condition`, skip the hook and leave condition evaluation to the HookExecutor implementation
- For each executable hook, output the following based on its `optional` flag:
  - **Mandatory hook** (`optional: false`) — **You MUST emit `EXECUTE_COMMAND:` for each mandatory hook**:
    ```
    ## Extension Hooks

    **Automatic Hook**: {extension}
    Executing: `/{command}`
    EXECUTE_COMMAND: {command}
    ```
    After emitting the block above you MUST actually invoke the hook and wait for it to finish before continuing. Run it the same way you would run the command yourself in this agent/session (the invocation may differ from the literal `{command}` id shown above, e.g. a skills-mode agent runs it as `/skill:speckit-...` or `$speckit-...`). Emitting the block alone does not run the hook.
  - **Optional hook** (`optional: true`):
    ```
    ## Extension Hooks

    **Optional Hook**: {extension}
    Command: `/{command}`
    Description: {description}

    Prompt: {prompt}
    To execute: `/{command}`
    ```

## Completion Report

Output path to generated tasks.md and summary:
- Total task count
- Task count per user story
- Parallel opportunities identified
- Independent test criteria for each story
- Suggested MVP scope (typically just User Story 1)
- Format validation: Confirm ALL tasks follow the checklist format (checkbox, ID, labels, file paths)

Context for task generation: {ARGS}

The tasks.md should be immediately executable - each task must be specific enough that an LLM can complete it without context beyond the feature's design documents. This does not require copying those documents into task descriptions.

## Task Generation Rules

**CRITICAL**: Tasks MUST be organized by user story to enable independent implementation and testing.

**Tests are OPTIONAL**: Only generate test tasks if explicitly requested in the feature specification or if user requests TDD approach.

### Checklist Format (REQUIRED)

Every task MUST strictly follow this format:

```text
- [ ] [TaskID] [P?] [Story?] Description with file path
```

**Format Components**:

1. **Checkbox**: ALWAYS start with `- [ ]` (markdown checkbox)
2. **Task ID**: Sequential number (T001, T002, T003...) in execution order
3. **[P] marker**: Include ONLY if task is parallelizable (different files, no dependencies on incomplete tasks)
4. **[Story] label**: REQUIRED for user story phase tasks only
   - Format: [US1], [US2], [US3], etc. (maps to user stories from spec.md)
   - Setup phase: NO story label
   - Foundational phase: NO story label
   - User Story phases: MUST have story label
   - Polish phase: NO story label
5. **Description**: Clear action with exact file path

**Examples**:

- ✅ CORRECT: `- [ ] T001 Create project structure per implementation plan`
- ✅ CORRECT: `- [ ] T005 [P] Implement authentication middleware in src/middleware/auth.py`
- ✅ CORRECT: `- [ ] T012 [P] [US1] Create User model in src/models/user.py`
- ✅ CORRECT: `- [ ] T014 [US1] Implement UserService in src/services/user_service.py`
- ❌ WRONG: `- [ ] Create User model` (missing ID and Story label)
- ❌ WRONG: `T001 [US1] Create model` (missing checkbox)
- ❌ WRONG: `- [ ] [US1] Create User model` (missing Task ID)
- ❌ WRONG: `- [ ] T001 [US1] Create model` (missing file path)

### Task Organization

1. **From User Stories (spec.md)** - PRIMARY ORGANIZATION:
   - Each user story (P1, P2, P3...) gets its own phase
   - Map all related components to their story:
     - Models needed for that story
     - Services needed for that story
     - Interfaces/UI needed for that story
     - If tests requested: Tests specific to that story
   - Mark story dependencies (most stories should be independent)

2. **From Contracts**:
   - Map each interface contract → to the user story it serves
   - If tests requested: Each interface contract → contract test task [P] before implementation in that story's phase

3. **From Data Model**:
   - Map each entity to the user story(ies) that need it
   - If entity serves multiple stories: Put in earliest story or Setup phase
   - Relationships → service layer tasks in appropriate story phase
   - data-model.md is the canonical source for field constraints (max/min length, nullable/required, enum values, validation rules), including constraints encoded in field types
   - Cite each constrained field explicitly using `data-model.md` and its exact `Entity.field` in the implementing task description; plain text or links are acceptable when both are unambiguous. A shared implementing task may cite multiple fields
   - Associate each cited field explicitly with its canonical definition. A field mention elsewhere in the task is not a citation merely because other fields in that task cite data-model.md
   - Use citations instead of duplicated constraint prose. Do not require verbatim copies of constraints in tasks.md. Do not restate unchanged constraints; state a constraint only when the task adds to or narrows the canonical rule, and identify that task-specific addition or narrowing. Task-specific constraints MUST NOT contradict the canonical field definition

4. **From Setup/Infrastructure**:
   - Shared infrastructure → Setup phase (Phase 1)
   - Foundational/blocking tasks → Foundational phase (Phase 2)
   - Story-specific setup → within that story's phase

### Phase Structure

- **Phase 1**: Setup (project initialization)
- **Phase 2**: Foundational (blocking prerequisites - MUST complete before user stories)
- **Phase 3+**: User Stories in priority order (P1, P2, P3...)
  - Within each story: Tests (if requested) → Models → Services → Endpoints → Integration
  - Each phase should be a complete, independently testable increment
- **Final Phase**: Polish & Cross-Cutting Concerns

## Done When

- [ ] tasks.md generated with all phases, task IDs, and file paths
- [ ] Extension hooks dispatched or skipped according to the rules in Mandatory Post-Execution Hooks above
- [ ] Completion reported to user with task count, story breakdown, and MVP scope


===== ARQUIVO: templates/constitution-template.md =====
# [PROJECT_NAME] Constitution
<!-- Example: Spec Constitution, TaskFlow Constitution, etc. -->

## Core Principles

### [PRINCIPLE_1_NAME]
<!-- Example: I. Library-First -->
[PRINCIPLE_1_DESCRIPTION]
<!-- Example: Every feature starts as a standalone library; Libraries must be self-contained, independently testable, documented; Clear purpose required - no organizational-only libraries -->

### [PRINCIPLE_2_NAME]
<!-- Example: II. CLI Interface -->
[PRINCIPLE_2_DESCRIPTION]
<!-- Example: Every library exposes functionality via CLI; Text in/out protocol: stdin/args → stdout, errors → stderr; Support JSON + human-readable formats -->

### [PRINCIPLE_3_NAME]
<!-- Example: III. Test-First (NON-NEGOTIABLE) -->
[PRINCIPLE_3_DESCRIPTION]
<!-- Example: TDD mandatory: Tests written → User approved → Tests fail → Then implement; Red-Green-Refactor cycle strictly enforced -->

### [PRINCIPLE_4_NAME]
<!-- Example: IV. Integration Testing -->
[PRINCIPLE_4_DESCRIPTION]
<!-- Example: Focus areas requiring integration tests: New library contract tests, Contract changes, Inter-service communication, Shared schemas -->

### [PRINCIPLE_5_NAME]
<!-- Example: V. Observability, VI. Versioning & Breaking Changes, VII. Simplicity -->
[PRINCIPLE_5_DESCRIPTION]
<!-- Example: Text I/O ensures debuggability; Structured logging required; Or: MAJOR.MINOR.BUILD format; Or: Start simple, YAGNI principles -->

## [SECTION_2_NAME]
<!-- Example: Additional Constraints, Security Requirements, Performance Standards, etc. -->

[SECTION_2_CONTENT]
<!-- Example: Technology stack requirements, compliance standards, deployment policies, etc. -->

## [SECTION_3_NAME]
<!-- Example: Development Workflow, Review Process, Quality Gates, etc. -->

[SECTION_3_CONTENT]
<!-- Example: Code review requirements, testing gates, deployment approval process, etc. -->

## Governance
<!-- Example: Constitution supersedes all other practices; Amendments require documentation, approval, migration plan -->

[GOVERNANCE_RULES]
<!-- Example: All PRs/reviews must verify compliance; Complexity must be justified; Use [GUIDANCE_FILE] for runtime development guidance -->

**Version**: [CONSTITUTION_VERSION] | **Ratified**: [RATIFICATION_DATE] | **Last Amended**: [LAST_AMENDED_DATE]
<!-- Example: Version: 2.1.1 | Ratified: 2025-06-13 | Last Amended: 2025-07-16 -->


===== ARQUIVO: templates/plan-template.md =====
# Implementation Plan: [FEATURE]

**Branch**: `[###-feature-name]` | **Date**: [DATE] | **Spec**: [spec.md](./spec.md)

**Note**: This template is filled in by the `__SPECKIT_COMMAND_PLAN__` command; its definition describes the execution workflow.

## Summary

[Extract from feature spec: primary requirement + technical approach from research]

## Technical Context

<!--
  ACTION REQUIRED: Replace the content in this section with the technical details
  for the project. The structure here is presented in advisory capacity to guide
  the iteration process.
-->

**Language/Version**: [e.g., Python 3.11, Swift 5.9, Rust 1.75 or NEEDS CLARIFICATION]

**Primary Dependencies**: [e.g., FastAPI, UIKit, LLVM or NEEDS CLARIFICATION]

**Storage**: [if applicable, e.g., PostgreSQL, CoreData, files or N/A]

**Testing**: [e.g., pytest, XCTest, cargo test or NEEDS CLARIFICATION]

**Target Platform**: [e.g., Linux server, iOS 15+, WASM or NEEDS CLARIFICATION]

**Project Type**: [e.g., library/cli/web-service/mobile-app/compiler/desktop-app or NEEDS CLARIFICATION]

**Performance Goals**: [domain-specific, e.g., 1000 req/s, 10k lines/sec, 60 fps or NEEDS CLARIFICATION]

**Constraints**: [domain-specific, e.g., <200ms p95, <100MB memory, offline-capable or NEEDS CLARIFICATION]

**Scale/Scope**: [domain-specific, e.g., 10k users, 1M LOC, 50 screens or NEEDS CLARIFICATION]

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

[Gates determined based on constitution file]

## Project Structure

### Documentation (this feature)

```text
specs/[###-feature]/
├── plan.md              # This file (__SPECKIT_COMMAND_PLAN__ command output)
├── research.md          # Phase 0 output (__SPECKIT_COMMAND_PLAN__ command)
├── data-model.md        # Phase 1 output (__SPECKIT_COMMAND_PLAN__ command)
├── quickstart.md        # Phase 1 output (__SPECKIT_COMMAND_PLAN__ command)
├── contracts/           # Phase 1 output (__SPECKIT_COMMAND_PLAN__ command)
└── tasks.md             # Phase 2 output (__SPECKIT_COMMAND_TASKS__ command - NOT created by __SPECKIT_COMMAND_PLAN__)
```

### Source Code (repository root)
<!--
  ACTION REQUIRED: Replace the placeholder tree below with the concrete layout
  for this feature. Delete unused options and expand the chosen structure with
  real paths (e.g., apps/admin, packages/something). The delivered plan must
  not include Option labels.
-->

```text
# [REMOVE IF UNUSED] Option 1: Single project (DEFAULT)
src/
├── models/
├── services/
├── cli/
└── lib/

tests/
├── contract/
├── integration/
└── unit/

# [REMOVE IF UNUSED] Option 2: Web application (when "frontend" + "backend" detected)
backend/
├── src/
│   ├── models/
│   ├── services/
│   └── api/
└── tests/

frontend/
├── src/
│   ├── components/
│   ├── pages/
│   └── services/
└── tests/

# [REMOVE IF UNUSED] Option 3: Mobile + API (when "iOS/Android" detected)
api/
└── [same as backend above]

ios/ or android/
└── [platform-specific structure: feature modules, UI flows, platform tests]
```

**Structure Decision**: [Document the selected structure and reference the real
directories captured above]

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| [e.g., 4th project] | [current need] | [why 3 projects insufficient] |
| [e.g., Repository pattern] | [specific problem] | [why direct DB access insufficient] |


===== ARQUIVO: templates/spec-template.md =====
# Feature Specification: [FEATURE NAME]

**Feature Branch**: `[###-feature-name]`

**Created**: [DATE]

**Status**: Draft

**Input**: User description: "$ARGUMENTS"

## User Scenarios & Testing *(mandatory)*

<!--
  IMPORTANT: User stories should be PRIORITIZED as user journeys ordered by importance.
  Each user story/journey must be INDEPENDENTLY TESTABLE - meaning if you implement just ONE of them,
  you should still have a viable MVP (Minimum Viable Product) that delivers value.

  Assign priorities (P1, P2, P3, etc.) to each story, where P1 is the most critical.
  Think of each story as a standalone slice of functionality that can be:
  - Developed independently
  - Tested independently
  - Deployed independently
  - Demonstrated to users independently
-->

### User Story 1 - [Brief Title] (Priority: P1)

[Describe this user journey in plain language]

**Why this priority**: [Explain the value and why it has this priority level]

**Independent Test**: [Describe how this can be tested independently - e.g., "Can be fully tested by [specific action] and delivers [specific value]"]

**Acceptance Scenarios**:

1. **Given** [initial state], **When** [action], **Then** [expected outcome]
2. **Given** [initial state], **When** [action], **Then** [expected outcome]

---

### User Story 2 - [Brief Title] (Priority: P2)

[Describe this user journey in plain language]

**Why this priority**: [Explain the value and why it has this priority level]

**Independent Test**: [Describe how this can be tested independently]

**Acceptance Scenarios**:

1. **Given** [initial state], **When** [action], **Then** [expected outcome]

---

### User Story 3 - [Brief Title] (Priority: P3)

[Describe this user journey in plain language]

**Why this priority**: [Explain the value and why it has this priority level]

**Independent Test**: [Describe how this can be tested independently]

**Acceptance Scenarios**:

1. **Given** [initial state], **When** [action], **Then** [expected outcome]

---

[Add more user stories as needed, each with an assigned priority]

### Edge Cases

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right edge cases.
-->

- What happens when [boundary condition]?
- How does system handle [error scenario]?

## Requirements *(mandatory)*

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right functional requirements.
-->

### Functional Requirements

- **FR-001**: System MUST [specific capability, e.g., "allow users to create accounts"]
- **FR-002**: System MUST [specific capability, e.g., "validate email addresses"]
- **FR-003**: Users MUST be able to [key interaction, e.g., "reset their password"]
- **FR-004**: System MUST [data requirement, e.g., "persist user preferences"]
- **FR-005**: System MUST [behavior, e.g., "log all security events"]

*Example of marking unclear requirements:*

- **FR-006**: System MUST authenticate users via [NEEDS CLARIFICATION: auth method not specified - email/password, SSO, OAuth?]
- **FR-007**: System MUST retain user data for [NEEDS CLARIFICATION: retention period not specified]

### Key Entities *(include if feature involves data)*

- **[Entity 1]**: [What it represents, key attributes without implementation]
- **[Entity 2]**: [What it represents, relationships to other entities]

## Success Criteria *(mandatory)*

<!--
  ACTION REQUIRED: Define measurable success criteria.
  These must be technology-agnostic and measurable.
-->

### Measurable Outcomes

- **SC-001**: [Measurable metric, e.g., "Users can complete account creation in under 2 minutes"]
- **SC-002**: [Measurable metric, e.g., "System handles 1000 concurrent users without degradation"]
- **SC-003**: [User satisfaction metric, e.g., "90% of users successfully complete primary task on first attempt"]
- **SC-004**: [Business metric, e.g., "Reduce support tickets related to [X] by 50%"]

## Assumptions

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right assumptions based on reasonable defaults
  chosen when the feature description did not specify certain details.
-->

- [Assumption about target users, e.g., "Users have stable internet connectivity"]
- [Assumption about scope boundaries, e.g., "Mobile support is out of scope for v1"]
- [Assumption about data/environment, e.g., "Existing authentication system will be reused"]
- [Dependency on existing system/service, e.g., "Requires access to the existing user profile API"]


===== ARQUIVO: templates/tasks-template.md =====
---

description: "Task list template for feature implementation"
---

# Tasks: [FEATURE NAME]

**Input**: Design documents from `/specs/[###-feature-name]/`

**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Tests**: The examples below include test tasks. Tests are OPTIONAL - only include them if explicitly requested in the feature specification.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

## Path Conventions

- **Single project**: `src/`, `tests/` at repository root
- **Web app**: `backend/src/`, `frontend/src/`
- **Mobile**: `api/src/`, `ios/src/` or `android/src/`
- Paths shown below assume single project - adjust based on plan.md structure

<!--
  ============================================================================
  IMPORTANT: The tasks below are SAMPLE TASKS for illustration purposes only.

  The __SPECKIT_COMMAND_TASKS__ command MUST replace these with actual tasks based on:
  - User stories from spec.md (with their priorities P1, P2, P3...)
  - Feature requirements from plan.md
  - Entities from data-model.md
  - Endpoints from contracts/

  Tasks MUST be organized by user story so each story can be:
  - Implemented independently
  - Tested independently
  - Delivered as an MVP increment

  DO NOT keep these sample tasks in the generated tasks.md file.
  ============================================================================
-->

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and basic structure

- [ ] T001 Create project structure per implementation plan
- [ ] T002 Initialize [language] project with [framework] dependencies
- [ ] T003 [P] Configure linting and formatting tools

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

Examples of foundational tasks (adjust based on your project):

- [ ] T004 Setup database schema and migrations framework
- [ ] T005 [P] Implement authentication/authorization framework
- [ ] T006 [P] Setup API routing and middleware structure
- [ ] T007 Create base models/entities that all stories depend on
- [ ] T008 Configure error handling and logging infrastructure
- [ ] T009 Setup environment configuration management

**Checkpoint**: Foundation ready - user story implementation can now begin in parallel

---

## Phase 3: User Story 1 - [Title] (Priority: P1) 🎯 MVP

**Goal**: [Brief description of what this story delivers]

**Independent Test**: [How to verify this story works on its own]

### Tests for User Story 1 (OPTIONAL - only if tests requested) ⚠️

> **NOTE: Write these tests FIRST, ensure they FAIL before implementation**

- [ ] T010 [P] [US1] Contract test for [endpoint] in tests/contract/test_[name].py
- [ ] T011 [P] [US1] Integration test for [user journey] in tests/integration/test_[name].py

### Implementation for User Story 1

- [ ] T012 [P] [US1] Create [Entity1] model in src/models/[entity1].py
- [ ] T013 [P] [US1] Create [Entity2] model in src/models/[entity2].py
- [ ] T014 [US1] Implement [Service] in src/services/[service].py (depends on T012, T013)
- [ ] T015 [US1] Implement [endpoint/feature] in src/[location]/[file].py
- [ ] T016 [US1] Add validation and error handling
- [ ] T017 [US1] Add logging for user story 1 operations

**Checkpoint**: At this point, User Story 1 should be fully functional and testable independently

---

## Phase 4: User Story 2 - [Title] (Priority: P2)

**Goal**: [Brief description of what this story delivers]

**Independent Test**: [How to verify this story works on its own]

### Tests for User Story 2 (OPTIONAL - only if tests requested) ⚠️

- [ ] T018 [P] [US2] Contract test for [endpoint] in tests/contract/test_[name].py
- [ ] T019 [P] [US2] Integration test for [user journey] in tests/integration/test_[name].py

### Implementation for User Story 2

- [ ] T020 [P] [US2] Create [Entity] model in src/models/[entity].py
- [ ] T021 [US2] Implement [Service] in src/services/[service].py
- [ ] T022 [US2] Implement [endpoint/feature] in src/[location]/[file].py
- [ ] T023 [US2] Integrate with User Story 1 components (if needed)

**Checkpoint**: At this point, User Stories 1 AND 2 should both work independently

---

## Phase 5: User Story 3 - [Title] (Priority: P3)

**Goal**: [Brief description of what this story delivers]

**Independent Test**: [How to verify this story works on its own]

### Tests for User Story 3 (OPTIONAL - only if tests requested) ⚠️

- [ ] T024 [P] [US3] Contract test for [endpoint] in tests/contract/test_[name].py
- [ ] T025 [P] [US3] Integration test for [user journey] in tests/integration/test_[name].py

### Implementation for User Story 3

- [ ] T026 [P] [US3] Create [Entity] model in src/models/[entity].py
- [ ] T027 [US3] Implement [Service] in src/services/[service].py
- [ ] T028 [US3] Implement [endpoint/feature] in src/[location]/[file].py

**Checkpoint**: All user stories should now be independently functional

---

[Add more user story phases as needed, following the same pattern]

---

## Phase N: Polish & Cross-Cutting Concerns

**Purpose**: Improvements that affect multiple user stories

- [ ] TXXX [P] Documentation updates in docs/
- [ ] TXXX Code cleanup and refactoring
- [ ] TXXX Performance optimization across all stories
- [ ] TXXX [P] Additional unit tests (if requested) in tests/unit/
- [ ] TXXX Security hardening
- [ ] TXXX Run quickstart.md validation

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories
- **User Stories (Phase 3+)**: All depend on Foundational phase completion
  - User stories can then proceed in parallel (if staffed)
  - Or sequentially in priority order (P1 → P2 → P3)
- **Polish (Final Phase)**: Depends on all desired user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: Can start after Foundational (Phase 2) - No dependencies on other stories
- **User Story 2 (P2)**: Can start after Foundational (Phase 2) - May integrate with US1 but should be independently testable
- **User Story 3 (P3)**: Can start after Foundational (Phase 2) - May integrate with US1/US2 but should be independently testable

### Within Each User Story

- Tests (if included) MUST be written and FAIL before implementation
- Models before services
- Services before endpoints
- Core implementation before integration
- Story complete before moving to next priority

### Parallel Opportunities

- All Setup tasks marked [P] can run in parallel
- All Foundational tasks marked [P] can run in parallel (within Phase 2)
- Once Foundational phase completes, all user stories can start in parallel (if team capacity allows)
- All tests for a user story marked [P] can run in parallel
- Models within a story marked [P] can run in parallel
- Different user stories can be worked on in parallel by different team members

---

## Parallel Example: User Story 1

```bash
# Launch all tests for User Story 1 together (if tests requested):
Task: "Contract test for [endpoint] in tests/contract/test_[name].py"
Task: "Integration test for [user journey] in tests/integration/test_[name].py"

# Launch all models for User Story 1 together:
Task: "Create [Entity1] model in src/models/[entity1].py"
Task: "Create [Entity2] model in src/models/[entity2].py"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational (CRITICAL - blocks all stories)
3. Complete Phase 3: User Story 1
4. **STOP and VALIDATE**: Test User Story 1 independently
5. Deploy/demo if ready

### Incremental Delivery

1. Complete Setup + Foundational → Foundation ready
2. Add User Story 1 → Test independently → Deploy/Demo (MVP!)
3. Add User Story 2 → Test independently → Deploy/Demo
4. Add User Story 3 → Test independently → Deploy/Demo
5. Each story adds value without breaking previous stories

### Parallel Team Strategy

With multiple developers:

1. Team completes Setup + Foundational together
2. Once Foundational is done:
   - Developer A: User Story 1
   - Developer B: User Story 2
   - Developer C: User Story 3
3. Stories complete and integrate independently

---

## Notes

- [P] tasks = different files, no dependencies
- [Story] label maps task to specific user story for traceability
- Each user story should be independently completable and testable
- Verify tests fail before implementing
- Commit after each task or logical group
- Stop at any checkpoint to validate story independently
- Avoid: vague tasks, same file conflicts, cross-story dependencies that break independence


===== ARQUIVO: templates/vscode-settings.json =====
{
    "chat.promptFilesRecommendations": {
        "speckit.constitution": true,
        "speckit.specify": true,
        "speckit.plan": true,
        "speckit.tasks": true,
        "speckit.implement": true
    },
    "chat.tools.terminal.autoApprove": {
        ".specify/scripts/bash/": true,
        ".specify/scripts/powershell/": true
    }
}


===== ARQUIVO: workflows/assess/workflow.yml =====
schema_version: "1.0"
workflow:
  id: "assess"
  name: "Idea Assessment Pipeline"
  version: "1.0.0"
  author: "GitHub"
  description: "Runs intake → research → define → shape → decide with a verdict review gate before a manual /speckit.specify handoff"

requires:
  # Matches the composed assess extension's requirement (extensions/assess/extension.yml).
  speckit_version: ">=0.9.0"

inputs:
  idea:
    type: string
    required: true
    prompt: "Raw idea (pasted text, URL, ticket, or codebase pointer)"
  slug:
    type: string
    required: true
    prompt: "Assessment slug (short kebab-case name, e.g. offline-mode)"
  integration:
    type: string
    default: "auto"
    prompt: "Integration to use (e.g. claude, copilot, gemini; 'auto' uses the project's initialized integration)"

steps:
  - id: intake
    command: speckit.assess.intake
    integration: "{{ inputs.integration }}"
    input:
      args: "{{ inputs.idea }} slug={{ inputs.slug }}"

  - id: research
    command: speckit.assess.research
    integration: "{{ inputs.integration }}"
    input:
      args: "slug={{ inputs.slug }}"

  - id: define
    command: speckit.assess.define
    integration: "{{ inputs.integration }}"
    input:
      args: "slug={{ inputs.slug }}"

  - id: shape
    command: speckit.assess.shape
    integration: "{{ inputs.integration }}"
    input:
      args: "slug={{ inputs.slug }}"

  - id: decide
    command: speckit.assess.decide
    integration: "{{ inputs.integration }}"
    input:
      args: "slug={{ inputs.slug }}"

  - id: review-verdict
    type: gate
    message: "Review the assessment verdict. A go verdict is handed off manually with the specify command; this workflow stops here."
    options: [approve, reject]
    on_reject: abort


===== ARQUIVO: workflows/bugfix/workflow.yml =====
schema_version: "1.0"
workflow:
  id: "bugfix"
  name: "Guided Bug Fix"
  version: "1.0.1"
  author: "GitHub"
  description: "Runs bug assess → human review gate → bug fix → bug test on a bug report"

requires:
  # Gate verdict inputs require CLI 0.15.1 or later.
  speckit_version: ">=0.15.1"

inputs:
  report:
    type: string
    required: true
    prompt: "Bug report (pasted text or URL)"
  slug:
    type: string
    required: true
    prompt: "Bug slug (short kebab-case name, e.g. login-timeout)"
  integration:
    type: string
    default: "auto"
    prompt: "Integration to use (e.g. claude, copilot, gemini; 'auto' uses the project's initialized integration)"
  bug_review_assessment_verdict:
    type: string
    default: ""

steps:
  - id: assess
    command: speckit.bug.assess
    integration: "{{ inputs.integration }}"
    input:
      args: "{{ inputs.report }} slug={{ inputs.slug }}"

  - id: review-assessment
    type: gate
    verdict_input: bug_review_assessment_verdict
    message: "Review the assessment before any code change."
    options: [approve, reject]
    on_reject: abort

  - id: fix
    command: speckit.bug.fix
    integration: "{{ inputs.integration }}"
    input:
      args: "slug={{ inputs.slug }}"

  - id: test
    command: speckit.bug.test
    integration: "{{ inputs.integration }}"
    input:
      args: "slug={{ inputs.slug }}"


===== ARQUIVO: workflows/speckit/workflow.yml =====
schema_version: "1.0"
workflow:
  id: "speckit"
  name: "Full SDD Cycle"
  version: "1.0.2"
  author: "GitHub"
  description: "Runs specify → plan → tasks → implement with review gates"

requires:
  # Gate verdict inputs require CLI 0.15.1 or later.
  speckit_version: ">=0.15.1"
  integrations:
    # The four commands below (specify, plan, tasks, implement) are core
    # spec-kit commands provided by every integration. The list here is an
    # advisory, non-exhaustive compatibility hint following the documented
    # ``any: [...]`` schema -- it is NOT a closed set. The workflow runs
    # against any integration the project was initialized with, including
    # ones not listed below, as long as that integration provides the four
    # core commands referenced in ``steps``.
    any:
      - "alquimia"
      - "claude"
      - "copilot"
      - "gemini"
      - "opencode"

inputs:
  spec:
    type: string
    required: true
    prompt: "Describe what you want to build"
  integration:
    type: string
    default: "auto"
    prompt: "Integration to use (e.g. claude, copilot, gemini; 'auto' uses the project's initialized integration)"
  speckit_review_spec_verdict:
    type: string
    default: ""
  speckit_review_plan_verdict:
    type: string
    default: ""

steps:
  - id: specify
    command: speckit.specify
    integration: "{{ inputs.integration }}"
    input:
      args: "{{ inputs.spec }}"

  - id: review-spec
    type: gate
    verdict_input: speckit_review_spec_verdict
    message: "Review the generated spec before planning."
    options: [approve, reject]
    on_reject: abort

  - id: plan
    command: speckit.plan
    integration: "{{ inputs.integration }}"
    input:
      args: "{{ inputs.spec }}"

  - id: review-plan
    type: gate
    verdict_input: speckit_review_plan_verdict
    message: "Review the plan before generating tasks."
    options: [approve, reject]
    on_reject: abort

  - id: tasks
    command: speckit.tasks
    integration: "{{ inputs.integration }}"
    input:
      args: "{{ inputs.spec }}"

  - id: implement
    command: speckit.implement
    integration: "{{ inputs.integration }}"
    input:
      args: "{{ inputs.spec }}"


===== ARQUIVO: workflows/README.md =====
# Workflows

This directory contains bundled workflow definitions and discovery catalogs.
The canonical user, authoring, CLI, and API documentation is published in
the [workflow documentation](https://github.github.io/spec-kit/workflows/overview.html).

## Directory contents

| Path | Purpose |
| --- | --- |
| `speckit/workflow.yml` | Full SDD delivery cycle |
| `bugfix/workflow.yml` | Bug assessment, fixing, and validation |
| `assess/workflow.yml` | Idea assessment process |
| `catalog.json` | First-party workflow catalog |
| `catalog.community.json` | Community workflow catalog |
| `step-catalog.json` | First-party custom-step catalog |
| `step-catalog.community.json` | Community custom-step catalog |

Community catalogs are discovery channels, not code-review or safety
endorsements. Users must vet workflow definitions, referenced scripts,
custom step packages, and overlays before installation and use.

## See also

- [Workflow CLI](https://github.github.io/spec-kit/workflows/cli.html)
- [Developing workflows](https://github.github.io/spec-kit/workflows/developing.html)
- [Workflow API](https://github.github.io/spec-kit/workflows/api.html)
- [Workflow catalogs](https://github.github.io/spec-kit/workflows/catalogs.html)
- [Publishing workflows](https://github.github.io/spec-kit/workflows/publishing.html)
- [Workflow steps](https://github.github.io/spec-kit/workflow-steps/overview.html)
- [Step catalogs](https://github.github.io/spec-kit/workflow-steps/catalogs.html)
- [Community workflows](https://github.github.io/spec-kit/community/workflows.html)
- [Community step types](https://github.github.io/spec-kit/community/workflow-steps.html)


===== ARQUIVO: presets/README.md =====
# Presets

This directory contains first-party preset assets, catalog data, and the
scaffold for creating presets. The canonical user and author documentation
is published in the [Presets guide](https://github.github.io/spec-kit/presets/overview.html).

## Directory contents

| Path | Purpose |
| --- | --- |
| `catalog.json` | First-party preset catalog |
| `catalog.community.json` | Community discovery catalog |
| `lean/` | Bundled lean process preset |
| `constitution-sync/` | Bundled, opt-in constitution synchronization preset |
| `scaffold/` | Example package to copy when authoring a preset |
| `self-test/` | Repository test fixture for preset contributions |

Community presets are independently maintained. Catalog inclusion is not a
code review, security endorsement, or support commitment; users must vet
third-party presets before installation.

## See also

- [CLI reference](https://github.github.io/spec-kit/presets/cli.html)
- [Developing presets](https://github.github.io/spec-kit/presets/developing.html)
- [API reference](https://github.github.io/spec-kit/presets/api.html)
- [Catalogs](https://github.github.io/spec-kit/presets/catalogs.html)
- [Publishing presets](https://github.github.io/spec-kit/presets/publishing.html)
- [Community presets](https://github.github.io/spec-kit/community/presets.html)


===== ARQUIVO: presets/constitution-sync/README.md =====
# Constitution Template Sync

An **opt-in** preset that restores materialized constitution workflows. It refreshes an unchanged
generated `.specify/memory/constitution.md` when constitution-providing presets are installed,
removed, enabled, disabled, or reprioritized. After `/constitution` updates the live file, it also
aligns `plan-template.md`, `spec-template.md`, `tasks-template.md`, project-local command files, and
guidance docs so they reflect the current principles.

This propagation used to be built into `/constitution`; it was dropped when the command moved to the
preset model. Installing this preset opts you back into materialization: preset stack changes refresh
the generated constitution, and `/constitution` propagates its guidance into reviewed, committed
artifacts instead of relying on runtime resolution alone.

> **What you're opting into.** Propagation was removed deliberately — it duplicates the constitution
> as the source of truth and can fight the composition stack (materialized edits get shadowed or
> clobbered on the next recompose). This preset knowingly **reintroduces** that behavior, and those
> tradeoffs, for teams that want it. Read the [caveats](#caveats-you-take-on) before installing.

For most projects the default composable stack is the **recommended** approach, and at organization
scale it is usually the stronger governance model. Runtime resolution keeps the live constitution as
the single source of truth (nothing to re-sync, so nothing drifts), and the stack composes the
**entire** Spec Kit ecosystem — not just the SDD commands, but every command, template, script and
extension — with explicit priority levels, strategies, and independent versioning. It is a
capability, not automatic governance: a core team authors its own organizational presets and
extensions, then owns, versions, and audits that policy in one place and rolls it across many
repositories, instead of scattering frozen, per-repo copies no central team can see. This preset is
a supported escape hatch for teams whose workflow depends on reviewing materialized artifacts
directly — useful as a bridge, though for org-wide policy the better long-term path is usually a
versioned preset a core team maintains.

## What it does

Its presence enables core's guarded install-time constitution reconciliation. Installing the preset
materializes the currently resolved `constitution-template`; later stack changes re-materialize it
only while the live file still matches its recorded generated-content hash. Human edits disable
automatic replacement.

It also ships a single `wrap`-strategy override of `speckit.constitution`. It composes on top of the
current core command (via `{CORE_TEMPLATE}`), so it stays forward-compatible with core changes, and
appends a propagation pass that, after the constitution is written:

- Aligns `plan/spec/tasks-template.md` in `.specify/templates/` with the updated principles.
- Updates **project-local** command files and guidance docs to correct stale references.
- Extends the Sync Impact Report in `.specify/memory/constitution.md` with the files it touched.

## What it does not do

- It does **not** change behavior for anyone who does not install it — the default runtime
  resolution model is untouched.
- It does **not** disable runtime resolution. `plan`, `tasks`, and `analyze` still read the live
  constitution every run; this preset adds materialized copies on top — it does not replace the
  source of truth.
- It does **not** overwrite an authored or edited constitution. Install-time reconciliation only
  replaces content whose provenance proves it is an unchanged generated file.
- It does **not** edit versioned, package-owned files — templates or command files provided or
  wrapped by another preset or extension. Those are recomposed from the resolution stack, so it
  only ever writes into your project's own `.specify/templates/` scaffolds and command files that
  are not managed by a preset/extension.

## When to use it

Install it **only** if your team treats the materialized templates and commands as
**reviewed, committed artifacts** — for example, if `plan-template.md`'s Constitution Check is
read in PRs as "here are our current gates" and is expected to track the constitution.

If you rely on the default runtime-resolution model, you do **not** need this preset: the live
constitution is already the single source of truth and there is nothing to sync.

## Caveats you take on

The preset resolution stack is how Spec Kit composes templates and commands going forward: they are
**layered, package-owned artifacts recomposed on demand**, not frozen files you edit in place.
Propagation is the opposite idea — it **materializes** guidance into files and freezes it. That
tension is the main thing to understand before installing:

- **Materialized copies can drift.** Anything propagated is a snapshot; if you amend the
  constitution and do not re-run `/constitution`, the copies fall out of sync. The default runtime
  model has no drift because it reads the live constitution every run.

- **Edits to composed files do not survive reconciliation.** If the rest of your SDD flow is
  preset/extension-managed, the commands it materializes (`speckit.plan`, `speckit.specify`,
  `speckit.tasks`, `speckit.analyze`, `speckit.implement`, …) are recomputed from the stack. Any
  guidance propagated into them is clobbered the next time the stack reconciles — on
  `specify integration use <key>` / `switch`, `specify integration upgrade`, or any preset/extension
  install or remove. The same applies to templates owned by another preset/extension. This is why
  the preset restricts itself to project-local files; propagation is reliable **only** for
  artifacts you own outright.

- **A pre-filled Constitution Check can bias `/plan`.** Materializing concrete gates into
  `plan-template.md` replaces the runtime pointer, so the first `/plan` pass may anchor on the
  frozen text. Keep the pointer unless you specifically want committed gates.

**Bottom line:** this preset fits projects whose governed templates and commands are project-local
artifacts they review, with the rest of the SDD flow on the plain bundled core. If your
`plan`/`specify`/`tasks`/`analyze` commands or templates come from other presets or extensions,
prefer the default runtime-resolution model.

## Installation

```bash
# constitution-sync is a bundled preset — no download needed
specify preset add constitution-sync
```

## Development

```bash
# Test from local directory
specify preset add --dev ./presets/constitution-sync

# Verify the wrapped command resolves
specify preset resolve speckit.constitution

# Remove when done
specify preset remove constitution-sync
```

## Migrating back to the default

To move back to runtime resolution, reset each materialized `## Constitution Check` section in
`.specify/templates/plan-template.md` to the pointer:

```text
## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

[Gates determined based on constitution file]
```

Then remove this preset. See `docs/upgrade.md` for details.

## License

MIT


===== ARQUIVO: presets/constitution-sync/commands/speckit.constitution.md =====
---
description: Create or update the project constitution, then propagate the amended guidance into dependent templates and installed command files (opt-in template sync).
strategy: wrap
handoffs:
  - label: Build Specification
    agent: speckit.specify
    prompt: Implement the feature specification based on the updated constitution. I want to build...
---

{CORE_TEMPLATE}

## Constitution Template Sync

> **This section supersedes the "Scope Guard" above for template and command propagation.**
> The core Scope Guard states that dependent templates and commands "are not modified here" —
> that restriction is intentionally lifted by this preset. Propagating amended guidance into the
> project's own dependent scaffolds and installed command files (as described below) **is in
> scope** whenever this preset is installed. The Scope Guard's other constraints still apply:
> do not implement features, generate application code, or touch artifacts unrelated to the
> constitution/template workflow.

After you have written the updated constitution above, perform a consistency propagation pass
so the dependent artifacts reflect the amended principles:

1. Read `.specify/templates/plan-template.md` and ensure any "Constitution Check" or rules align
   with the updated principles. Only materialize concrete gate text here if your team intends to
   review it as committed content; otherwise leave the runtime pointer
   `[Gates determined based on constitution file]` in place so `/plan` fills it from the live
   constitution.
2. Read `.specify/templates/spec-template.md` for scope/requirements alignment — update if the
   constitution adds/removes mandatory sections or constraints.
3. Read `.specify/templates/tasks-template.md` and ensure task categorization reflects new or
   removed principle-driven task types (e.g., observability, versioning, testing discipline).
4. Read each installed Spec Kit command file for your agent (including this one) — named
   `speckit.*` or `speckit-*` (dot or hyphen depending on the agent), or laid out as
   `speckit-<name>/SKILL.md` for skills-based integrations, e.g. in `.github/agents/`,
   `.github/skills/`, `.claude/skills/`, or your agent's equivalent commands directory — to verify
   no outdated references (CLAUDE-only or other agent-specific names) remain when generic guidance
   is required. **Only hand-edit a command file if it is a project-local file not managed by a
   preset or extension.** Command files that are composed from the resolution stack (anything
   provided or wrapped by a preset/extension) must be regenerated through the stack — do **not**
   edit them in place, because reconciliation (`specify integration use`, `specify integration
   upgrade`, or any preset/extension install/remove) will clobber the edits.
5. Read any runtime guidance docs (e.g., `README.md`, `docs/quickstart.md`, or agent-specific
   guidance files if present) and update references to principles that changed.

Then extend the Sync Impact Report at the top of `.specify/memory/constitution.md` with:

- Templates requiring updates (✅ updated / ⚠ pending) with file paths.

**Do not edit versioned preset- or extension-provided template or command files directly.** Those
artifacts are owned by their packages and are recomposed on the package's next update or on stack
reconciliation — hand edits are clobbered. Limit propagation to the project's own
`.specify/templates/` scaffolds and to command files that are not managed by a preset or extension.


===== ARQUIVO: presets/lean/README.md =====
# Lean Workflow

A minimal preset that strips the Spec Kit workflow down to its essentials — just the prompt, just the artifact.

## When to Use

Use Lean when you want the structured specify → plan → tasks → implement pipeline without the ceremony of the full templates. Each command produces a single focused Markdown file with no boilerplate sections to fill in.

## Commands Included

| Command | Output | Description |
|---------|--------|-------------|
| `speckit.specify` | `spec.md` | Create a specification from a feature description |
| `speckit.plan` | `plan.md` | Create an implementation plan from the spec |
| `speckit.tasks` | `tasks.md` | Create dependency-ordered tasks from spec and plan |
| `speckit.implement` | *(code)* | Execute all tasks in order, marking progress |
| `speckit.constitution` | `constitution.md` | Create or update the project constitution |

## What It Replaces

Lean overrides the five core workflow commands with self-contained prompts that produce each artifact directly — no separate template files involved. The result is a shorter, more direct workflow.

## Installation

```bash
# Lean is a bundled preset — no download needed
specify preset add lean
```

## Development

```bash
# Test from local directory
specify preset add --dev ./presets/lean

# Verify commands resolve
specify preset resolve speckit.specify

# Remove when done
specify preset remove lean
```

## License

MIT


===== ARQUIVO: presets/lean/commands/speckit.constitution.md =====
---
description: Create or update the project constitution.
---

## User Input

```text
$ARGUMENTS
```

## Scope Guard

This command's own work is limited to creating or updating the project constitution and
propagating constitution-driven changes to dependent Spec Kit artifacts.

- Classify every part of the user input as constitution content or a separate non-governance
  intent. Feature implementation, code generation, refactoring, build, and deployment requests
  are examples of non-governance intents.
- You **MUST NOT** execute any non-governance intent. Defer each one to `Next Actions`.
- You **MUST NOT** create, modify, or delete application source files or other artifacts
  unrelated to the constitution workflow.
- If an instruction could be either constitution content or a non-governance intent, ask for
  clarification before making changes.
- After updating the constitution, list each deferred intent in a `Next Actions` section with an
  appropriate follow-up Spec Kit command, such as `__SPECKIT_COMMAND_SPECIFY__`, but do not
  invoke it.
- Omit `Next Actions` when there are no non-governance intents.

## Outline

1. Create or update the project constitution and store it in `.specify/memory/constitution.md`.
   - Project name, guiding principles, non-negotiable rules
   - Derive from user input and existing repo context (README, docs)


===== ARQUIVO: presets/lean/commands/speckit.implement.md =====
---
description: Execute the implementation plan by processing all tasks in tasks.md.
---

## User Input

```text
$ARGUMENTS
```

## Outline

1. Read `.specify/feature.json` to get the feature directory path.

2. **Load context**: `.specify/memory/constitution.md` and `<feature_directory>/spec.md` and `<feature_directory>/plan.md` and `<feature_directory>/tasks.md`.

3. **Execute tasks** in order:
   - Complete each task before moving to the next
   - Mark completed tasks by changing `- [ ]` to `- [x]` in `<feature_directory>/tasks.md`
   - Halt on failure and report the issue

4. **Validate**: Verify all tasks are completed and the implementation matches the spec.


===== ARQUIVO: presets/lean/commands/speckit.plan.md =====
---
description: Create a plan and store it in plan.md.
---

## User Input

```text
$ARGUMENTS
```

## Outline

1. Read `.specify/feature.json` to get the feature directory path.

2. **Load context**: `.specify/memory/constitution.md` and `<feature_directory>/spec.md`.

3. Create an implementation plan and store it in `<feature_directory>/plan.md`.
   - Technical context: tech stack, dependencies, project structure
   - Design decisions, architecture, file structure


===== ARQUIVO: presets/lean/commands/speckit.specify.md =====
---
description: Create a specification and store it in spec.md.
---

## User Input

```text
$ARGUMENTS
```

## Outline

1. **Ask the user** for the feature directory path (e.g., `specs/my-feature`). Do not proceed until provided.

2. Create the directory and write `.specify/feature.json`:
   ```json
   { "feature_directory": "<feature_directory>" }
   ```

3. Create a specification from the user input and store it in `<feature_directory>/spec.md`.
   - Overview, functional requirements, user scenarios, success criteria
   - Every requirement must be testable
   - Make informed defaults for unspecified details


===== ARQUIVO: presets/lean/commands/speckit.tasks.md =====
---
description: Create the tasks needed for implementation and store them in tasks.md.
---

## User Input

```text
$ARGUMENTS
```

## Outline

1. Read `.specify/feature.json` to get the feature directory path.

2. **Load context**: `.specify/memory/constitution.md` and `<feature_directory>/spec.md` and `<feature_directory>/plan.md`.

3. Create dependency-ordered implementation tasks and store them in `<feature_directory>/tasks.md`.
   - Every task uses checklist format: `- [ ] [TaskID] Description with file path`
   - Organized by phase: setup, foundational, user stories in priority order, polish


===== ARQUIVO: presets/scaffold/README.md =====
# My Preset

A custom preset for Spec Kit. Copy this directory and customize it to create your own.

## Templates Included

| Template | Type | Description |
|----------|------|-------------|
| `spec-template` | template | Custom feature specification template (overrides core and extensions) |
| `myext-template` | template | Override of the myext extension's report template |
| `speckit.specify` | command | Custom specification command (overrides core) |
| `speckit.myext.myextcmd` | command | Override of the myext extension's myextcmd command |

## Development

1. Copy this directory: `cp -r presets/scaffold my-preset`
2. Edit `preset.yml` — set your preset's ID, name, description, and templates
3. Add or modify templates in `templates/`
4. Test locally: `specify preset add --dev ./my-preset`
5. Verify resolution: `specify preset resolve spec-template`
6. Remove when done testing: `specify preset remove my-preset`

## Manifest Reference (`preset.yml`)

Required fields:
- `schema_version` — always `"1.0"`
- `preset.id` — lowercase alphanumeric with hyphens
- `preset.name` — human-readable name
- `preset.version` — semantic version (e.g. `1.0.0`)
- `preset.description` — brief description
- `requires.speckit_version` — version constraint (e.g. `>=0.1.0`)
- `provides.templates` — list of templates with `type`, `name`, and `file`

## Template Types

- **template** — Document scaffolds (spec-template.md, plan-template.md, tasks-template.md, etc.)
- **command** — AI agent workflow prompts (e.g. speckit.specify, speckit.plan)
- **script** — Custom scripts (reserved for future use)

## Publishing

See the [Preset Publishing Guide](https://github.github.io/spec-kit/presets/publishing.html) for details on submitting to the catalog.

## License

MIT


===== ARQUIVO: presets/scaffold/commands/speckit.myext.myextcmd.md =====
---
description: "Override of the myext extension's myextcmd command"
---

<!-- Preset override for speckit.myext.myextcmd -->

You are following a customized version of the myext extension's myextcmd command.

When executing this command:

1. Read the user's input from $ARGUMENTS
2. Follow the standard myextcmd workflow
3. Additionally, apply the following customizations from this preset:
   - Add compliance checks before proceeding
   - Include audit trail entries in the output

> CUSTOMIZE: Replace the instructions above with your own.
> This file overrides the command that the "myext" extension provides.
> When this preset is installed, all agents (Claude, Gemini, Copilot, etc.)
> will use this version instead of the extension's original.


===== ARQUIVO: presets/scaffold/commands/speckit.specify.md =====
---
description: "Create a feature specification (preset override)"
scripts:
  sh: scripts/bash/create-new-feature.sh "{ARGS}"
  ps: scripts/powershell/create-new-feature.ps1 "{ARGS}"
---

## User Input

```text
$ARGUMENTS
```

Given the feature description above:

1. **Create the feature branch** by running the script:
   - Bash: `{SCRIPT} --json --short-name "<short-name>" "<description>"`
   - The JSON output contains BRANCH_NAME and SPEC_FILE paths.

2. **Read the spec-template** to see the sections you need to fill.

3. **Write the specification** to SPEC_FILE, replacing the placeholders in each section
   (Overview, Requirements, Acceptance Criteria) with details from the user's description.


===== ARQUIVO: presets/scaffold/templates/myext-template.md =====
# MyExt Report

> This template overrides the one provided by the "myext" extension.
> Customize it to match your needs.

## Summary

Brief summary of the report.

## Details

- Detail 1
- Detail 2

## Actions

- [ ] Action 1
- [ ] Action 2

<!--
  CUSTOMIZE: This template takes priority over the myext extension's
  version of myext-template. The extension's original is still available
  if you remove this preset.
-->


===== ARQUIVO: presets/scaffold/templates/spec-template.md =====
# Feature Specification: [FEATURE NAME]

**Created**: [DATE]
**Status**: Draft

## Overview

[Brief description of the feature]

## Requirements

- [ ] Requirement 1
- [ ] Requirement 2

## Acceptance Criteria

- [ ] Criterion 1
- [ ] Criterion 2


===== ARQUIVO: presets/self-test/commands/speckit.specify.md =====
---
description: "Self-test override of the specify command"
---

<!-- preset:self-test -->

You are following the self-test preset's version of the specify command.

When creating a specification, follow this process:

1. Read the user's requirements from $ARGUMENTS
2. Create a specification document using the spec-template
3. Include all standard sections plus the self-test marker

> This command is provided by the self-test preset.


===== ARQUIVO: presets/self-test/commands/speckit.wrap-test.md =====
---
description: "Self-test wrap command — pre/post around core"
strategy: wrap
---

## Preset Pre-Logic

preset:self-test wrap-pre

{CORE_TEMPLATE}

## Preset Post-Logic

preset:self-test wrap-post


===== ARQUIVO: presets/self-test/templates/checklist-template.md =====
# Checklist (Self-Test Preset)

<!-- preset:self-test -->

> This template is provided by the self-test preset.

## Pre-Implementation

- [ ] Spec reviewed
- [ ] Plan approved

## Post-Implementation

- [ ] Tests passing
- [ ] Documentation updated


===== ARQUIVO: presets/self-test/templates/constitution-template.md =====
# Constitution (Self-Test Preset)

<!-- preset:self-test -->

> This template is provided by the self-test preset.

## Principles

1. Principle 1
2. Principle 2

## Guidelines

- Guideline 1
- Guideline 2


===== ARQUIVO: presets/self-test/templates/plan-template.md =====
# Implementation Plan (Self-Test Preset)

<!-- preset:self-test -->

> This template is provided by the self-test preset.

## Approach

Describe the implementation approach.

## Steps

1. Step 1
2. Step 2

## Dependencies

- Dependency 1

## Risks

- Risk 1


===== ARQUIVO: presets/self-test/templates/spec-template.md =====
# Feature Specification (Self-Test Preset)

<!-- preset:self-test -->

> This template is provided by the self-test preset.

## Overview

Brief description of the feature.

## Requirements

- Requirement 1
- Requirement 2

## Design

Describe the design approach.

## Acceptance Criteria

- [ ] Criterion 1
- [ ] Criterion 2


===== ARQUIVO: presets/self-test/templates/tasks-template.md =====
# Tasks (Self-Test Preset)

<!-- preset:self-test -->

> This template is provided by the self-test preset.

## Task List

- [ ] Task 1
- [ ] Task 2

## Estimation

| Task | Estimate |
|------|----------|
| Task 1 | TBD |
| Task 2 | TBD |


===== ARQUIVO: presets/constitution-sync/preset.yml =====
schema_version: "1.0"

preset:
  id: "constitution-sync"
  name: "Constitution Template Sync"
  version: "1.0.0"
  description: "Opt-in: restores guarded install-time constitution seeding and /constitution propagation for teams that treat materialized templates as reviewed artifacts."
  author: "github"
  repository: "https://github.com/github/spec-kit"
  license: "MIT"

requires:
  # Requires the runtime-resolution baseline (#3790, shipped in 0.14.4) where the
  # core /constitution command no longer propagates. Installing this preset on an
  # older core would double-apply propagation.
  speckit_version: ">=0.14.4"

provides:
  templates:
    - type: "command"
      name: "speckit.constitution"
      file: "commands/speckit.constitution.md"
      description: "Wrap /constitution to also propagate guidance into dependent templates and command files"
      strategy: "wrap"

tags:
  - "constitution"
  - "governance"
  - "templates"
  - "compatibility"


===== ARQUIVO: presets/lean/preset.yml =====
schema_version: "1.0"

preset:
  id: "lean"
  name: "Lean Workflow"
  version: "1.0.0"
  description: "Minimal core workflow commands - just the prompt, just the artifact"
  author: "github"
  repository: "https://github.com/github/spec-kit"
  license: "MIT"

requires:
  speckit_version: ">=0.6.0"

provides:
  templates:
    - type: "command"
      name: "speckit.specify"
      file: "commands/speckit.specify.md"
      description: "Lean specify - create spec.md from a feature description"
      replaces: "speckit.specify"

    - type: "command"
      name: "speckit.plan"
      file: "commands/speckit.plan.md"
      description: "Lean plan - create plan.md from the spec"
      replaces: "speckit.plan"

    - type: "command"
      name: "speckit.tasks"
      file: "commands/speckit.tasks.md"
      description: "Lean tasks - create tasks.md from plan and spec"
      replaces: "speckit.tasks"

    - type: "command"
      name: "speckit.implement"
      file: "commands/speckit.implement.md"
      description: "Lean implement - execute tasks from tasks.md"
      replaces: "speckit.implement"

    - type: "command"
      name: "speckit.constitution"
      file: "commands/speckit.constitution.md"
      description: "Lean constitution - create or update project constitution"
      replaces: "speckit.constitution"

tags:
  - "lean"
  - "minimal"
  - "workflow"
  - "core"


===== ARQUIVO: presets/scaffold/preset.yml =====
schema_version: "1.0"

preset:
  # CUSTOMIZE: Change 'my-preset' to your preset ID (lowercase, hyphen-separated)
  id: "my-preset"

  # CUSTOMIZE: Human-readable name for your preset
  name: "My Preset"

  # CUSTOMIZE: Update version when releasing (semantic versioning: X.Y.Z)
  version: "1.0.0"

  # CUSTOMIZE: Brief description (under 200 characters)
  description: "Brief description of what your preset provides"

  # CUSTOMIZE: Your name or organization name
  author: "Your Name"

  # CUSTOMIZE: GitHub repository URL (create before publishing)
  repository: "https://github.com/your-org/spec-kit-preset-my-preset"

  # REVIEW: License (MIT is recommended for open source)
  license: "MIT"

# Requirements for this preset
requires:
  # CUSTOMIZE: Minimum spec-kit version required
  speckit_version: ">=0.1.0"

# Templates provided by this preset
provides:
  templates:
    # CUSTOMIZE: Define your template overrides
    # Templates are document scaffolds (spec-template.md, plan-template.md, etc.)
    #
    # Strategy options (optional, defaults to "replace"):
    #   replace  - Fully replaces the lower-priority template (default)
    #   prepend  - Places this content BEFORE the lower-priority template
    #   append   - Places this content AFTER the lower-priority template
    #   wrap     - Uses {CORE_TEMPLATE} placeholder (templates/commands) or
    #              $CORE_SCRIPT placeholder (scripts), replaced with lower-priority content
    #
    # Note: Scripts only support "replace" and "wrap" strategies.
    - type: "template"
      name: "spec-template"
      file: "templates/spec-template.md"
      description: "Custom feature specification template"
      replaces: "spec-template"  # Which core template this overrides (optional)

    # ADD MORE TEMPLATES: Copy this block for each template
    # - type: "template"
    #   name: "plan-template"
    #   file: "templates/plan-template.md"
    #   description: "Custom plan template"
    #   replaces: "plan-template"

    # COMPOSITION EXAMPLES:
    # The `file` field points to the content file (can differ from the
    # convention path `templates/<name>.md`). The `name` field identifies
    # which template to compose with in the priority stack.
    #
    # Append additional sections to an existing template:
    # - type: "template"
    #   name: "spec-template"
    #   file: "templates/spec-addendum.md"
    #   description: "Add compliance section to spec template"
    #   strategy: "append"
    #
    # Wrap a command with preamble/sign-off:
    # - type: "command"
    #   name: "speckit.specify"
    #   file: "commands/specify-wrapper.md"
    #   description: "Wrap specify command with compliance checks"
    #   strategy: "wrap"
    #   # In the wrapper file, use {CORE_TEMPLATE} where the original content goes

    # OVERRIDE EXTENSION TEMPLATES:
    # Presets sit above extensions in the resolution stack, so you can
    # override templates provided by any installed extension.
    # For example, if the "myext" extension provides a spec-template,
    # the preset's version above will take priority automatically.

    # Override a template provided by the "myext" extension:
    - type: "template"
      name: "myext-template"
      file: "templates/myext-template.md"
      description: "Override myext's report template"
      replaces: "myext-template"

    # Command overrides (AI agent workflow prompts)
    # Presets can override both core and extension commands.
    # Commands are automatically registered into all detected agent
    # directories (.claude/commands/, .gemini/commands/, etc.)

    # Override a core command:
    - type: "command"
      name: "speckit.specify"
      file: "commands/speckit.specify.md"
      description: "Custom specification command"
      replaces: "speckit.specify"

    # Override an extension command (e.g. from the "myext" extension):
    - type: "command"
      name: "speckit.myext.myextcmd"
      file: "commands/speckit.myext.myextcmd.md"
      description: "Override myext's myextcmd command with custom workflow"
      replaces: "speckit.myext.myextcmd"

    # Script templates (reserved for future use)
    # - type: "script"
    #   name: "create-new-feature"
    #   file: "scripts/bash/create-new-feature.sh"
    #   description: "Custom feature creation script"
    #   replaces: "create-new-feature"

# CUSTOMIZE: Add relevant tags (2-5 recommended)
# Used for discovery in catalog
tags:
  - "example"
  - "preset"


===== ARQUIVO: presets/self-test/preset.yml =====
schema_version: "1.0"

preset:
  id: "self-test"
  name: "Self-Test Preset"
  version: "1.0.0"
  description: "A preset that overrides all core templates for testing purposes"
  author: "github"
  repository: "https://github.com/github/spec-kit"
  license: "MIT"

requires:
  speckit_version: ">=0.1.0"

provides:
  templates:
    - type: "template"
      name: "spec-template"
      file: "templates/spec-template.md"
      description: "Self-test spec template"
      replaces: "spec-template"

    - type: "template"
      name: "plan-template"
      file: "templates/plan-template.md"
      description: "Self-test plan template"
      replaces: "plan-template"

    - type: "template"
      name: "tasks-template"
      file: "templates/tasks-template.md"
      description: "Self-test tasks template"
      replaces: "tasks-template"

    - type: "template"
      name: "checklist-template"
      file: "templates/checklist-template.md"
      description: "Self-test checklist template"
      replaces: "checklist-template"

    - type: "template"
      name: "constitution-template"
      file: "templates/constitution-template.md"
      description: "Self-test constitution template"
      replaces: "constitution-template"

    - type: "command"
      name: "speckit.specify"
      file: "commands/speckit.specify.md"
      description: "Self-test override of the specify command"
      replaces: "speckit.specify"

    - type: "command"
      name: "speckit.wrap-test"
      file: "commands/speckit.wrap-test.md"
      description: "Self-test wrap strategy command"

tags:
  - "testing"
  - "self-test"


===== ARQUIVO: design/catalogs.md =====
# Remote Catalog Contracts

This document records the behavior-preserving contracts of Spec Kit's
remote/catalog-backed primitives:

- extensions
- presets
- integrations
- workflows
- workflow step types
- bundles

It defines the boundary for a future shared catalog layer. It does not require
the current implementations to move into that layer, and it does not change any
existing trust, installation, network, cache, or user-interface behavior.

[Shared Command Application Architecture](shared.md) remains the governing
application-layer design. A future catalog layer is a focused domain service
below CLI and MCP adapters, not a central command dispatcher or adapter-owned
abstraction.

## Out of scope

Two other uses of the word "catalog" are intentionally separate:

- `ArtifactCatalog` resolves locally installed artifact contributions and
  composition stacks. It is not a remote source catalog.
- `specify_cli.mcp_server.catalog` is the explicit inventory of MCP command
  exposure. It describes tools and adapter metadata, not downloadable content.

Neither belongs in the shared remote catalog layer described here.

## Current source models

The implementations use two source-stack models.

### Replacement-layer catalogs

Extensions, presets, integrations, workflows, and workflow step types resolve
exactly one source layer:

1. An environment override can replace every configured/default source.
2. A project config replaces the user and built-in layers when that project
   config contributes an active stack.
3. A user config replaces the built-in layer when it contributes an active
   stack.
4. Otherwise the built-in official and community sources are used.

Within the selected layer, lower numeric `priority` means higher precedence.
Equal priorities preserve source-file order because the current loaders use a
stable sort.

The built-in official source permits installation. The built-in community
source is discovery-only. Environment overrides are currently install-enabled.
Configured sources default to discovery-only when `install_allowed` is omitted.

Environment-value normalization is not uniform. Extensions and presets test the
raw variable for presence and then strip it, so a whitespace-only value selects
the override path and fails URL validation. Integrations, workflows, and
workflow steps strip first, so a whitespace-only value is ignored and
resolution continues to project, user, or built-in configuration.

| Primitive | Environment override | Project config | User config |
| --- | --- | --- | --- |
| Extensions | `SPECKIT_CATALOG_URL` | `.specify/extension-catalogs.yml` | `~/.specify/extension-catalogs.yml` |
| Presets | `SPECKIT_PRESET_CATALOG_URL` | `.specify/preset-catalogs.yml` | `~/.specify/preset-catalogs.yml` |
| Integrations | `SPECKIT_INTEGRATION_CATALOG_URL` | `.specify/integration-catalogs.yml` | `~/.specify/integration-catalogs.yml` |
| Workflows | `SPECKIT_WORKFLOW_CATALOG_URL` | `.specify/workflow-catalogs.yml` | `~/.specify/workflow-catalogs.yml` |
| Workflow steps | `SPECKIT_STEP_CATALOG_URL` | `.specify/step-catalogs.yml` | `~/.specify/step-catalogs.yml` |

The source entry shape is effectively:

```yaml
catalogs:
  - name: team
    url: https://example.com/catalog.json
    priority: 10
    install_allowed: false
    description: Optional text
```

`name` is display/provenance data, not the content identifier used for
shadowing.

### Scope-merging bundle catalogs

Bundles merge sources by source `id` across built-in, user, and project scopes:

1. Built-in sources establish the fallback.
2. User sources replace built-in sources with the same `id`.
3. Project sources replace user or built-in sources with the same `id`.
4. Sources with distinct IDs remain in the effective stack.

The final stack sorts by `(priority, id)`, so source ID is the deterministic
tie-breaker. Bundle source configuration is project-writable through
`.specify/bundle-catalogs.yml`; callers may also supply a user config directory
when loading the stack. There is no bundle environment override.

Bundle sources use an explicit policy enum rather than a boolean:

```yaml
schema_version: "1.0"
catalogs:
  - id: team
    url: https://example.com/bundles.json
    priority: 10
    install_policy: discovery-only
```

Supported bundle source schemes are `https`, `file`, `builtin`, and local
filesystem paths. The other five catalog types accept remote HTTPS URLs.
All six types reject plain HTTP catalog sources, including localhost and
loopback addresses, before network access. This intentionally removes the
former local-development HTTP exception so every source layer follows the
same HTTPS policy. Local HTTPS development servers need a certificate trusted
by Python's TLS client using its default OpenSSL trust configuration, which may
differ from browser or operating-system trust. `SSL_CERT_FILE` can select a PEM
CA bundle containing the development CA. Archive download policies are separate
and unchanged.

## Configuration semantics

The active-stack readers for all six primitives reject a non-mapping YAML root,
a non-list non-null `catalogs` value, and non-mapping source entries. Validation
phase and accepted values otherwise differ:

- Replacement-layer loaders validate remote URLs while reading the active
  stack. Bundle resolution validates source structure while materializing
  `CatalogSource` values, but the bundle catalog command reader's `_read()`
  only validates the outer configuration shape and schema version.
  `add_source()` materializes and validates existing entries before appending,
  while `remove_source()` intentionally filters raw mappings by ID or URL
  without validating their other fields. This lets users remove a hand-edited
  invalid source instead of being trapped by the invalid entry.
- Workflow and workflow-step catalog removal retains configuration-shape and
  priority validation, but skips URL validation. Removal never fetches a source,
  so legacy HTTP entries do not prevent removing either that source or an
  unrelated HTTPS entry. Discovery and fetching still require HTTPS. Removal
  retains priority order, with YAML declaration order breaking ties.
- All readers reject boolean priorities. Replacement-layer loaders otherwise
  call `int(value)`, so a fractional numeric value such as `1.9` is truncated
  to `1`. Bundle `CatalogSource` materialization rejects booleans and floats
  rather than coercing them, but `_read()` and `remove_source()` can carry or
  remove those raw values without materializing them.
- Replacement-layer loaders reject malformed remote URLs and all plain
  HTTP while resolving the active stack. Bundle source validation depends on
  the path: catalog commands validate supported schemes and remote security
  before writing, while a hand-edited stack is revalidated by the fetcher when
  used.
- Presets, workflows, workflow steps, and both bundle readers treat
  `catalogs: null` as contributing no entries. Extensions and integrations
  treat it as an empty selected config and fail closed.

The current empty-config behavior is intentionally not uniform:

| Primitive | Empty document / `null` | Missing or empty `catalogs` | Entries with no usable URL |
| --- | --- | --- | --- |
| Extensions | Error | Error | Error |
| Integrations | Error | Error | Error |
| Presets | Layer contributes nothing | Layer contributes nothing | Layer contributes nothing |
| Workflows | Layer contributes nothing | Layer contributes nothing | Error when a non-empty list has no usable URL |
| Workflow steps | Layer contributes nothing | Layer contributes nothing | Error when a non-empty list has no usable URL |
| Bundles, resolution reader | Empty document contributes nothing; explicit `null` is malformed | Contributes nothing | Source validation fails |
| Bundles, config command reader | Missing/empty document returns an empty project list; explicit `null` is malformed | Returns an empty project list | Source validation occurs when materializing entries |

These differences are historical contracts, not recommendations. A future
unification must make any semantic change explicit, separately reviewed, and
covered as a behavior change rather than silently normalizing the readers.

Bundle configuration accepts a missing schema version for backward
compatibility, accepts forward-compatible `1.x` versions, and rejects an
unsupported major version. The other source config files are currently
unversioned.

## Fetching, redirects, and cache behavior

Catalog payload fetches are bounded and use the repository's authenticated HTTP
helpers where supported. Remote source URLs must be validated before use and
after redirects.

Current behavior differs by primitive:

- Extensions and presets use one-hour per-URL caches, retain legacy cache names
  for the official source, validate every redirect hop, validate cached payload
  shape, and treat cache read/write failures as best-effort.
- Integrations use one-hour per-URL caches and apply their catalog-specific URL
  validator on every redirect hop and to a changed terminal URL. The shared HTTP
  redirect handler also applies its strict scheme, host, and remote-to-local
  policy on every hop. Integrations validate cached payload shape, discard
  invalid cache entries when possible, and treat cache writes as best-effort.
- Workflows use one-hour per-URL caches, validate every redirect hop, and fall
  back to any readable stale cache after transport, bounded-read, UTF-8 decoding,
  or JSON parsing errors. Initial URL, redirect, and final URL validation
  rejections bypass stale-cache fallback, whether raised by a catalog validator
  or the shared HTTP handler, and retain their cause in a workflow catalog
  error. A freshly parsed non-object payload is rejected after the fallback
  boundary; the payload root must be a mapping before merge.
- Workflow steps follow the workflow cache/fallback model, validate every
  redirect hop, and disable cache use when the cache path contains a symlink.
  Duplicate JSON fields are re-raised as fatal validation errors before stale
  fallback; a freshly parsed non-object payload is also rejected after the
  fallback boundary.
- Bundle catalog fetchers do not maintain a general remote TTL cache. Built-in
  sources fetch repository catalogs when online and fall back to packaged
  snapshots only for catalog-unavailable failures; malformed or unsafe content
  is not masked by the snapshot. Bundle stacks memoize parsed payloads for the
  lifetime of one stack instance. When translating an HTTP status error, the
  fetcher closes its response body before propagating the catalog error, while
  retaining the original exception as its cause and preserving status-based
  fallback classification.

A future shared fetch boundary may share URL validation, redirect validation,
bounded reads, cache records, and error types. It must preserve each
primitive's fallback policy until a separate behavior change is approved.

The workflow and step URL-policy behavior above is an intentional transport
hardening change: stale metadata must not mask a rejected URL or redirect during
an online fetch, particularly when bundles rely on the result to validate a
reference. Previously, a catalog callback could reject a redirect or final URL
and still return expired metadata. Both catalog and shared HTTP validators now
preserve these rejections as definitive catalog errors; ordinary fetch failures
retain their existing stale-cache fallback. The shared redirect handler checks
raw `Location` and legacy `URI` headers before urllib can normalize malformed
absolute targets or raise an unclassified parsing error. Valid relative and
scheme-relative redirects retain urllib's normal resolution behavior.

## Payload validation ownership

The shared source layer should own source configuration, fetching, cache
mechanics, and source provenance. The primitive remains responsible for its
payload schema and entry semantics:

- extension catalogs validate the `extensions` mapping and extension metadata
- preset catalogs validate the `presets` mapping and preset metadata
- integration catalogs validate the `integrations` mapping and integration
  metadata
- workflow catalogs validate workflow records
- workflow-step catalogs validate step records, including duplicate identifiers
- bundle catalogs validate their schema version and strongly typed bundle
  entries

Domain validation must happen before installation side effects. The shared
layer must not turn malformed payloads into empty successful results.

## Source failures

Recoverable source-fetch errors can be skipped by extensions, presets,
integrations, workflows, and workflow steps so another selected source remains
usable. Validation errors are not uniformly recoverable:

- Extensions and integrations emit warnings for failed sources and raise when
  every source fails. Because integration release-history validation happens
  during `_fetch_single_catalog`, malformed release history is represented as
  an `IntegrationCatalogError`, so the merge warns, skips that source, and can
  expose a lower-precedence copy.
- Preset lookup preserves the first fetch error when no source is readable;
  preset search converts recoverable fetch failures, including rejected
  redirects, to an empty result when no source is readable, regardless of source
  order. Invalid source configuration (`PresetValidationError`) is fatal in
  search and is validated before fetching, including rejected HTTP catalog URLs.
  `PresetCatalogValidationError` remains fatal: search can fail on invalid
  lower-precedence content even after reading a valid higher source, while a
  targeted lookup can return as soon as it finds the requested higher entry.
- Workflow and step merges count source failures and raise when every source
  fails. Workflow-step duplicate JSON fields and duplicate IDs are fatal
  validation errors rather than skippable source-fetch errors.
- Workflow and step fetches may use readable stale cache data after broad
  fetch-path failures, including transport errors, bounded-read failures,
  decoding failures, and malformed JSON. All URL-policy rejections bypass
  stale-cache fallback, including during forced refresh, independently of
  which validator rejects the URL first. Fresh non-object payloads and step
  duplicate-field errors also remain outside that fallback.

Bundle lookup is fail-fast in precedence order: loading a source error stops
the operation. Built-in fetch fallback is handled inside the bundle fetcher,
not by skipping the source in `CatalogStack`.

These are visible behavior differences. A shared layer needs a declared source
failure strategy per caller rather than one implicit global policy.

## Shadowing, provenance, search, and lookup

For well-formed entries from readable sources, the highest-precedence source
that defines a content ID wins. A lower-precedence copy is shadowed even when:

- the lower copy matches a search query that the winning copy does not
- the lower copy permits installation and the winning copy is discovery-only
- the lower copy contains a requested historical version absent from the
  winning copy

Search must describe the same winning entry that lookup/install would resolve;
it must not expose an unreachable shadowed entry.

Malformed entry handling is an established exception:

- Extensions, integrations, workflows, and workflow steps skip non-mapping
  entries during merge, so a well-formed lower-precedence copy can win.
- Preset search skips non-mapping entries and can show a lower-precedence copy,
  but targeted preset lookup/install treats a malformed matching entry as
  fatal and does not fall through.
- Bundle payload parsing rejects malformed entries rather than skipping them.
- Integration release-history validation occurs at fetch time; an invalid
  higher source is skipped as a failed source, allowing a lower copy and its
  installation policy to win.

Resolved/search results preserve source provenance:

- replacement-layer catalogs annotate records with `_catalog_name` and
  `_install_allowed`
- bundles return a `ResolvedBundle` carrying its `CatalogSource`, and the
  materialized entry records `source_id` and `source_policy`

Provenance is semantic data needed for installation policy checks and
diagnostics. It is not presentation-only metadata.

## Exact historical release selection

All six primitives support selecting the advertised current version or an
exact historical release from the winning well-formed entry. Selection:

- never falls through to a lower-precedence source
- accepts PEP 440-equivalent spellings where the current selector does
- preserves the release spelling advertised by the catalog
- materializes historical release fields without inheriting current-only
  download, checksum, compatibility, or similar metadata
- reports or returns "not found" when the winning entry does not advertise the
  requested release

Malformed release history is a validation failure, but its failure phase
matters. Extensions, presets, workflows, workflow steps, and bundles do not
consult a lower source after the winning entry fails release selection.
Integrations validate history while fetching a source, so the merge can skip
that source and select a lower copy instead.

## Intended shared-layer boundary

`src/specify_cli/catalogs.py` already provides a narrow shared starting point:
`CatalogEntry` and `CatalogStackBase` centralize source-entry fields, remote URL
validation, and YAML config loading. Extensions and integrations subclass that
base today. Presets, workflows, workflow steps, and bundles retain independent
source models and loaders, and fetching, cache, merge, failure, payload, and
release behavior remains primitive-owned for all six domains.

A broader shared catalog domain, whether evolved in `specify_cli.catalogs` or
split into focused adjacent modules, may own:

- typed source identity, scope, priority, trust/install policy, and provenance
- config parsing primitives with an explicit empty-config policy
- environment/project/user/built-in source resolution strategies
- stable source ordering and shadowing
- authenticated bounded fetches and per-hop redirect validation
- cache interfaces and explicitly selected stale/offline fallback strategies
- source-failure strategies
- generic "winning source first" search/lookup orchestration

Primitive modules continue to own:

- payload and entry schemas
- release metadata fields and domain-specific validation
- install/download planning and side effects
- CLI prompting, warnings, rendering, and exit codes
- MCP schemas, annotations, and protocol errors

The shared layer must accept explicit project and user paths. It must not read
mutable process working-directory state, prompt, print, infer trust from
machine-readable mode, or make a source installable merely because it is
reachable.

## Migration constraints

Refactoring into the shared layer must be incremental and behavior-preserving:

1. Keep the characterization matrix passing.
2. Move one independently testable concern at a time.
3. Preserve existing import and monkeypatch paths where tests or consumers rely
   on them, including `specify_cli.catalogs.CatalogEntry`,
   `specify_cli.catalogs.CatalogStackBase`, and the extension/integration
   package exports and subclass patch points built on those types.
4. Do not normalize empty configs, source failure handling, cache fallback, or
   trust defaults in a structural PR.
5. Treat any intended normalization as a separate behavior change with positive
   and negative evidence under
   [Testing deterministic behavior](../CONTRIBUTING.md#testing-deterministic-behavior).


===== ARQUIVO: design/cli.md =====
# Specify CLI Command Architecture

This document defines the CLI adapter structure for Specify commands. It
explains where Typer handlers, CLI infrastructure, CLI-private phases, nested
command groups, and their tests belong.

Every CLI leaf that has another delivery adapter invokes the shared application
operation defined by
[Shared Command Application Architecture](shared.md). This document owns the
CLI surface; it does not redefine semantic validation, orchestration, results,
warnings, errors, or side effects.

The extension command hierarchy under
[Nested command groups](#nested-command-groups) supplies the reference shape
used in this document. The separate
[Extension Architecture](extension.md) defines extension-domain behavior and
boundaries. Do not create extra modules merely to make a small command conform
visually.

## Design goals

The CLI structure should make the answer to "where does this command live?"
predictable from the command line itself.

The design optimizes for:

- **Direct navigation:** a command maps to an obvious source file and test.
- **Small working context:** changing one command should not require loading an
  entire command group into memory.
- **Parallel development:** unrelated commands should rarely require edits to
  the same file.
- **Explicit ownership:** shared infrastructure and command-private behavior
  should not be mixed.
- **Adapter discipline:** CLI modules invoke shared operations rather than
  becoming the application implementation.
- **Stable behavior:** structural refactoring must preserve registration,
  output, error handling, compatibility paths, and tests.
- **Agentic development:** coding agents should be able to infer the relevant
  files from the CLI surface without broad repository searches.

## Naming and ownership

### Registered command modules

Each real CLI command uses:

```text
command_<name>.py
```

For example:

```text
specify extension add           -> extensions/command_add.py
specify extension set-priority  -> extensions/command_set_priority.py
specify extension update        -> extensions/command_update.py
```

Only modules representing actual CLI commands use the non-underscored
`command_*.py` prefix. A command module owns:

- The Typer-decorated handler.
- User-facing arguments and options.
- Mapping parsed values into the shared operation request.
- CLI prompting, progress, rendering, JSON streams, and exit-code mapping.
- Small helpers used only by that command.

Semantic validation, application orchestration, typed outcomes, warnings,
expected errors, and side effects belong below the adapter as defined in
[the shared design](shared.md). A CLI-only command may keep small behavior in
its command module, but behavior needed by another adapter must first move to a
shared operation or domain module.

The command function's docstring is user-facing because Typer may display it
as help text. A module docstring is internal and should identify the command,
registration path, and any adjacent private implementation modules.

### Command-private implementation modules

When a CLI adapter has cohesive *CLI-specific* phases that are independently
understandable or testable, use:

```text
_command_<name>_<phase>.py
```

For example:

```text
command_init.py
_command_init_prompting.py
_command_init_rendering.py
```

The leading underscore marks the module as private implementation. The
`command_init` portion groups it with the registered handler in searches and
file listings. The phase suffix communicates its ownership.

Private phase modules must not register additional CLI commands. The public
`command_<name>.py` module remains the sole CLI adapter.

Split a command when a phase:

- Is specific to CLI invocation or presentation.
- Has distinct invariants or failure behavior.
- Can be tested as a meaningful boundary.
- Has enough implementation detail to distract from the CLI handler.
- Is likely to change independently from other phases.

If the phase performs semantic validation, planning, mutation, rollback, or
other behavior another adapter needs, use `_operation_<name>_<phase>.py`
instead, following [the shared design](shared.md#naming-and-layout).

Do not split a command solely because it crossed an arbitrary line count.
Excessive fragmentation makes control flow harder to follow and increases the
number of files an agent must inspect.

### Command-group infrastructure

For a multi-command group, `_commands.py` owns:

- The command group's Typer application.
- Registration of the group's command modules.
- CLI infrastructure genuinely shared by multiple commands or external CLI
  flows.
- Thin compatibility forwarders needed to preserve established import or
  monkeypatch paths.

`_commands.py` must not contain decorated command handlers. A helper used by
only one command belongs in that command's module or one of its private phase
modules.

Compatibility forwarders do not transfer ownership back to `_commands.py`.
They should remain thin and delegate to the module that owns the behavior.
Avoid turning `_commands.py` into a service locator for new code.

### Package `__init__.py`

The package `__init__.py` owns the package's domain API and package-level
behavior. It should provide a brief map to the CLI modules, but it is not the
home for command handlers.

Moving command handlers out of `__init__.py` keeps importing the domain package
separate from understanding or modifying its CLI surface.

## Nested command groups

Nested CLI groups use directories matching the command surface:

```text
specify extension catalog add
                          list
                          remove
```

maps to:

```text
extensions/
├── catalog/
│   ├── __init__.py
│   ├── _helpers.py
│   ├── command_add.py
│   ├── command_list.py
│   └── command_remove.py
├── command_add.py
├── command_list.py
└── ...
```

The nested package's `__init__.py` owns its Typer application and registration.
Shared helpers for that nested surface can live in `_helpers.py`.

A nested CLI hierarchy may also be the root of a bounded subdomain when its
concept depends on the parent domain but owns a distinct resource and lifecycle
that the parent commands do not cover. In that case, keep the subdomain's
non-command modules and its `command_*.py` adapters together in the nested
package. Storage, validation, composition, or distribution behavior specific to
that resource are signals that the namespace is a domain root, not merely a CLI
group.

Creating a nested CLI package solely to group commands does not transfer
same-named parent-domain behavior into that package. If an existing domain
module merely collides with a new nested command namespace, keep the
implementation in the parent domain package (or a focused domain module there).
Preserve an established import path through thin compatibility exports from the
nested package when required.

Do not add a nested `_commands.py` merely for symmetry. Create one only when
the nested group develops substantial shared command infrastructure that no
longer fits cleanly in `__init__.py` and `_helpers.py`.

### Singular command groups

Use the repository's plural command-package convention even when a user-facing
CLI namespace is singular. The `specify self` group therefore lives in
`specify_cli/selfs/`, while the established `specify_cli._version` module
remains the version-domain API and monkeypatch surface. The command adapters
resolve patch-owned `_version` attributes at execution time, and `_version`
re-exports the command symbols for compatibility.

Do not create a nested directory for an implementation phase that is not a CLI
subcommand. For example, an `update/` directory would incorrectly suggest an
`extension update ...` subcommand group. Use `_command_update_<phase>.py` for
a CLI-private phase and `_operation_update_<phase>.py` for semantic validation,
planning, mutation, rollback, or other behavior shared with another adapter.

## Registration

Command registration remains centralized at the command-group boundary.

For the extension group:

1. `src/specify_cli/extensions/_commands.py` owns `extension_app`.
2. `_commands.register()` registers the nested catalog group.
3. It imports each `command_*.py` module so its decorator registers the
   handler.
4. It attaches `extension_app` to the root application.

The nested catalog group follows the same pattern through
`catalog.register()`.

Registration imports should be explicit and ordered consistently. Do not rely
on filesystem discovery to import arbitrary modules, because command exposure
should remain reviewable in one place.

## Shared operation invocation

The CLI adapter maps parsed arguments and options into the shared typed request,
invokes the operation, and renders its outcome.

For project-scoped commands, the adapter supplies the explicit project or
target directory. When the user omits it, the CLI uses the cwd captured when
the invocation begins. The shared operation validates and resolves that path;
neither layer changes process-wide cwd.

The CLI runs with the invoking user's ordinary operating-system permissions.
It does not construct a shared policy or filesystem runtime. Prompting remains
CLI-specific:

- `--json`, `--non-interactive`, and local invocation do not imply `force`.
- External-source trust and overwrite consent remain explicit request values.
- A prompt may collect consent before constructing or retrying the request, but
  the adapter does not add consent silently.
- Network and self-modifying behavior remain those defined by the operation and
  CLI contract.

## Test structure

Command-focused tests mirror the source command surface under
`tests/specify_cli/`.

For example:

```text
src/specify_cli/extensions/command_add.py
tests/specify_cli/extensions/test_command_add.py

src/specify_cli/extensions/catalog/command_add.py
tests/specify_cli/extensions/catalog/test_command_add.py
```

CLI-private phases use:

```text
src/specify_cli/_command_init_prompting.py
tests/specify_cli/test_command_init_prompting.py
```

The primary `test_command_<name>.py` suite verifies the public command surface.
Phase-specific suites verify detailed invariants without obscuring the primary
command behavior.

CLI adapter tests verify explicit targets outside the launch directory and the
rule that machine modes do not add force, trust, or destructive consent.

Shared operation and phase tests use `test_operation_<name>.py` and
`test_operation_<name>_<phase>.py` as defined in
[the shared testing structure](shared.md#testing-structure). They do not move
under `test_command_*.py` merely because the CLI is one caller.

Domain source remains in the parent package's `__init__.py` or a focused
domain module without the `command_` prefix. Its mirrored tests use the domain
subject name, for example:

```text
src/specify_cli/integrations/__init__.py      # catalog domain API
tests/specify_cli/integrations/test_catalog.py

src/specify_cli/integrations/command_search.py
tests/specify_cli/integrations/test_command_search.py
```

Do not put `test_<domain>.py` under a nested command directory merely because
the domain has the same name as that CLI namespace. The nested directory is
reserved for `test_command_<name>.py` suites that exercise its actual
subcommands.

When a domain implementation is split into private modules, mirror those
boundaries in its tests, dropping the source module's leading underscore:

| Preset implementation | Mirrored test under `tests/specify_cli/presets/` |
| --- | --- |
| `_manifest.py` | `test_manifest.py` |
| `_registry.py` | `test_registry.py` |
| `_catalog.py` | `test_catalog.py` |
| `_resolver.py` | `test_resolver.py` |
| `_manager.py` | `test_manager.py` |
| `_manager_commands.py` | `test_manager_commands.py` |
| `_manager_skills.py` | `test_manager_skills.py` |

`test_manager_commands.py` exercises domain command-artifact behavior, not a
registered CLI handler. The `test_command_*.py` suites continue to cover the
CLI surface. `test_catalog.py` belongs at the parent preset package level;
`catalog/test_command_*.py` covers the nested catalog CLI. Package export
compatibility is covered separately by `test_domain_exports.py`.

Not every test is a command test, even when it belongs in the mirrored package
tree:

- Domain model, registry, manager, and catalog behavior belongs at the parent
  package level, not under a nested command namespace and not in
  `test_command_*.py`. Existing consolidated domain suites such as
  `tests/test_extensions.py` may remain in place until separately reorganized.
- Cross-domain CLI contracts remain with the broader integration tests.
- Shared fixtures belong in the narrowest `conftest.py` that serves all of
  their consumers.
- Test helpers should be shared rather than copied when both command and domain
  tests depend on the same behavior.

Moving tests must preserve coverage rather than duplicating it. Run both the
new command-focused suites and the legacy suites from which tests were moved.
For domain splits, also run all new domain suites and any remaining cross-domain
tests in the legacy file. Compare full-suite collection before and after the
move: the count must not decrease, and every existing parametrized test case
must remain represented. A matching total alone does not prove preservation.

## Reference layout

An extension command group using the shared application boundary has this
shape:

```text
src/specify_cli/extensions/
├── __init__.py
├── _commands.py
├── command_add.py
├── command_disable.py
├── command_enable.py
├── command_info.py
├── command_list.py
├── command_remove.py
├── command_search.py
├── command_set_priority.py
├── command_update.py
├── _operation_update.py
├── _operation_update_discovery.py
├── _operation_update_artifacts.py
├── _operation_update_transaction.py
└── catalog/
    ├── __init__.py
    ├── _helpers.py
    ├── command_add.py
    ├── command_list.py
    └── command_remove.py
```

The update command illustrates the distinction:

- `command_update.py` is the registered CLI adapter.
- `_operation_update.py` is the shared application entry point.
- `_operation_update_discovery.py` determines available updates.
- `_operation_update_artifacts.py` prepares and validates update archives.
- `_operation_update_transaction.py` owns backup, installation, rollback, and
  cleanup behavior for every adapter.

## Decision guide

When deciding where code belongs:

| Question | Location |
|---|---|
| Does it define a real CLI command? | `command_<name>.py` |
| Is it a small CLI-only mapping or rendering helper? | That command module |
| Is it a cohesive CLI-only phase? | `_command_<name>_<phase>.py` |
| Does it define semantic validation or orchestration for an operation? | Existing domain module or `_operation_<name>.py` |
| Is it a cohesive shared operation phase? | `_operation_<name>_<phase>.py` |
| Is it CLI infrastructure shared by multiple command adapters? | `_commands.py` or a focused CLI helper |
| Does it define a nested CLI namespace? | A directory matching that namespace |
| Is it shared only by commands in a nested namespace? | The nested package's `_helpers.py` |
| Is it domain behavior independent of the CLI? | The package domain modules, not command modules |

## Anti-patterns

Avoid:

- Adding decorated handlers back to `_commands.py` or package `__init__.py`.
- Naming a private implementation module `command_*.py`.
- Creating nested directories that do not correspond to CLI namespaces.
- Creating `_commands.py` files only for visual symmetry.
- Keeping semantic validation, orchestration, or side effects in a CLI adapter
  when another adapter exposes the same logical operation.
- Calling or parsing another delivery adapter instead of invoking the shared
  operation.
- Moving command-private helpers into shared infrastructure preemptively.
- Duplicating fixtures or helpers to make tests appear more mirrored.
- Splitting a linear function into many files without cohesive phase
  boundaries.
- Changing established monkeypatch or import paths without either migrating
  their consumers or preserving a thin compatibility forwarder.

## Review checklist

For a new or refactored command:

- [ ] The CLI path maps predictably to a `command_<name>.py` module.
- [ ] Only the real command module registers a handler.
- [ ] The owning hierarchy records exactly one MCP inventory disposition for
      the CLI leaf, including when it is unavailable or excluded.
- [ ] If another adapter exposes the operation, the CLI adapter maps into the
      shared operation defined by `design/shared.md`.
- [ ] For a multi-adapter operation, semantic validation, orchestration, and
      side effects are below the CLI adapter.
- [ ] When a shared request exists, project and target directories map into it
      explicitly.
- [ ] CLI-private phase modules use `_command_<name>_<phase>.py`; shared phases
      use `_operation_<name>_<phase>.py`.
- [ ] `_commands.py` contains only group infrastructure and genuinely shared
      CLI behavior.
- [ ] Nested directories correspond to real CLI namespaces.
- [ ] Command tests mirror the source structure.
- [ ] Domain and cross-domain tests remain in their appropriate suites.
- [ ] Compatibility paths and user-visible help remain unchanged unless the
      change explicitly requires otherwise.
- [ ] Focused tests, relevant legacy suites, lint, and the full test suite pass.


===== ARQUIVO: design/extension.md =====
# Extension Architecture

This document defines the implemented architecture of Spec Kit extensions.
Extensions are project-local content packages that contribute commands, skills,
templates, scripts, hooks, runtime events, and configuration without adding
Python code to the extension runtime.

The implementation and executable tests are the source of truth for this
document. The command adapter conventions in
[Specify CLI Command Architecture](cli.md), the multi-adapter boundary in
[Shared Command Application Architecture](shared.md), MCP exposure in
[Specify MCP Command Architecture](mcp.md), and agent output formats in
[Agent Integration Design](integration.md) remain authoritative for those
respective concerns.

## Responsibilities and boundaries

The extension domain under `src/specify_cli/extensions/` owns:

- parsing and validating `extension.yml`;
- compatibility and command-namespace validation;
- project-local installation, enablement, disablement, update, and removal;
- the installed-extension registry and catalog stack;
- registration and cleanup of extension commands and generated skills;
- layered extension configuration;
- declarative hook registration; and
- extension lifecycle CLI commands.

Adjacent domains own behavior that extensions participate in:

- integrations render extension commands or skills into the active agent's
  native layout and refresh those outputs when the active integration changes;
- presets and artifacts resolve extension-provided commands, templates, and
  scripts as layers in the composed artifact stack;
- events validate and project extension-declared runtime events into supported
  agent-native event configuration;
- bundles install and remove extension components by calling the extension
  manager rather than reimplementing extension lifecycle behavior; and
- shared download, archive, authentication, file-change, and path-safety
  helpers provide common infrastructure.

An extension is declarative content. It does not register Python plugins,
replace CLI handlers, or import executable package code. External executable
agent adapters are integrations and follow
[the separate integration trust model](integration.md#external-adapter-package-contract).

## Manifest contract

Every extension root contains `extension.yml` with schema version `1.0`. The
required top-level mappings are:

```yaml
schema_version: "1.0"
extension:
  id: example
  name: Example
  version: "1.0.0"
  description: Example extension
requires:
  speckit_version: ">=1.0"
provides:
  commands:
    - name: speckit.example.run
      file: commands/speckit.example.run.md
```

`extension.id` is a lowercase alphanumeric-and-hyphen slug. The version is
parsed as a PEP 440 version, and `requires.speckit_version` is enforced against
the installed CLI. Optional extension metadata includes authoring,
categorization, effect, repository, license, tags, and support information.
Most optional metadata is descriptive; it does not grant trust or filesystem
access.

An extension must provide at least one command, hook, event, template, or
script. Supported behavioral declarations are:

- `provides.commands`: canonical `speckit.<extension-id>.<command>` names,
  source files, descriptions, optional aliases, and optional `resources`;
- `provides.templates`: named template files;
- `provides.scripts`: named script entries with optional runtime declarations
  from `bash`, `powershell`, and `python`;
- `provides.config`: templates scaffolded into the installed extension
  directory without overwriting existing files;
- `hooks`: one or more command bindings for a Spec Kit workflow event; and
- `events`: validated agent-runtime event bindings handled by the events
  domain.

Manifest paths are relative to the extension root. Absolute paths, traversal,
and unsafe command or alias output names are rejected. Templates and scripts
always have `replace` semantics when they participate in artifact resolution;
extensions cannot author preset composition strategies.

Each command's `resources` is an optional list of non-empty extension-root-relative
file paths or gitignore-style patterns, using the `.extensionignore` dialect.
Backslashes are normalized; absolute paths, `..` segments, negation, and invalid
patterns are rejected. At installation or skill rendering, each explicit file
must exist and each wildcard must match regular files in the installed package;
symlink matches and a destination of `SKILL.md` are rejected. Wildcards skip the root `extension.yml` and the `.specify-dev` development render cache, so the set never depends on render history. Matches are
sorted and deduplicated. A non-empty list enables skill copy mode, preserving
source-relative paths under each rendered skill. Missing or empty lists retain
no-copy rendering. See [Skill resources](../docs/extensions/developing.md#skill-resources)
for authoring guidance and the working-directory caveat. Symlinks are out of scope: the install copy resolves links in the package, so resolution sees their targets as regular files and does not trace where they came from.

Primary command names must use the extension's namespace. Installation rejects
names and aliases that exactly match a name from another installed extension,
and rejects names whose normalized agent output form conflicts with a core
command. Installed-extension comparisons are not normalized, so differently
spelled names can still converge on the same output path for a particular
renderer. A small set of legacy two-segment command names is normalized to the
canonical form with a warning; hook and event command references are rewritten
consistently.

## Project state and filesystem layout

Extension state is project-local:

```text
.specify/
├── extension-catalogs.yml          # optional project catalog stack
├── extensions.yml                  # installed IDs and declarative hook bindings
└── extensions/
    ├── .registry                   # installed lifecycle and output ownership metadata
    ├── .cache/                     # catalog metadata and downloaded archives
    ├── .backup/                    # removed config and update rollback material
    ├── .rescue-staging-<hash>/     # temporary durable kept-config rescue
    └── <extension-id>/
        ├── extension.yml
        ├── commands/
        ├── templates/
        ├── scripts/
        └── *-config.yml
```

The JSON `.registry` is the lifecycle source of truth for installed
extensions. Each valid entry records version, source provenance, manifest
hash, enablement, priority, installation time, registered command outputs,
registered skills, and, where needed, hashes proving ownership of generic
integration artifacts. `skill_resource_hashes` records copied resource SHA-256
hashes in `project` and `home` buckets, keyed by their recorded paths relative
to the project root and `Path.home()` respectively. Missing or empty buckets
mean no recorded resources. Project scope takes precedence if both roots contain
the destination; destinations outside both roots receive no copies and produce
a warning. Home directories can be shared across projects, so project-local
registry hashes are not exclusive cross-project authority. Lower numeric
priority has higher precedence; ties are ordered by extension ID.

`.specify/extensions.yml` is a separate YAML projection used by declarative
hooks. It contains a normalized installed list, hook bindings, and settings.
It does not replace `.registry`.

Catalog configuration resolves in this order:

1. `SPECKIT_CATALOG_URL`, which replaces the whole stack;
2. `.specify/extension-catalogs.yml`;
3. `~/.specify/extension-catalogs.yml`; then
4. the built-in installable catalog followed by the discovery-only community
   catalog.

Extension configuration merges, from lowest to highest precedence:

1. the top-level `defaults` and `config.defaults` in `extension.yml`, merged
   with `config.defaults` winning on conflicting keys;
2. `.specify/extensions/<id>/<id>-config.yml`;
3. `.specify/extensions/<id>/local-config.yml`; and
4. `SPECKIT_<NORMALIZED_EXTENSION_ID>_*` environment variables.

Configuration files are treated as data. Invalid or unreadable YAML degrades
to an empty layer. Environment variables are nested by underscore-separated
keys, and longer installed extension IDs win ambiguous prefix matches.

Removal and force-reinstallation preserve only top-level files named
`*-config.yml` or `*-config.local.yml`. The runtime `local-config.yml`
override matches the first suffix and is covered by that preservation
convention.

## Lifecycle and data flow

### Discovery

`specify extension search` and `info` merge active catalogs in ascending
priority order. The first catalog defining an extension ID wins. Fetch
failures are isolated per catalog; the operation fails only when no active
catalog can be fetched. Catalog caches are project-local and expire after one
hour; malformed or unreadable cache entries are ignored and refetched.

The built-in community catalog is discovery-only. Its entries may be listed
and inspected but cannot be installed until the user chooses a direct URL or
places the extension in an install-enabled catalog they control.

### Installation

Installation accepts:

- a bundled extension shipped with the current Spec Kit distribution;
- a local directory, including development mode;
- an install-enabled catalog entry; or
- an explicitly trusted HTTPS archive URL.

All routes converge on `ExtensionManager.install_from_directory()` after safe
archive extraction when applicable. The manager:

1. validates the manifest, compatibility, priority, command namespace, and
   install conflicts;
2. when the generic integration is active, validates its registration
   settings, command sources, and unsafe existing output collisions;
3. loads `.extensionignore` and validates declared skill resources, then
   preserves eligible configuration before any destructive force reinstall;
4. copies the extension under `.specify/extensions/<id>/`, honoring
   `.extensionignore`;
5. renders commands or skills for the active integration;
6. registers hooks and the installed projection in `extensions.yml`;
7. commits lifecycle and ownership metadata to `.registry`;
8. restores executable bits for project scripts.

Configuration scaffolding is a caller-owned follow-up rather than a shared
manager step. `extension add`, `extension enable`, and bundle installation call
`scaffold_config()` without overwriting existing targets. Extension
installation during `init` and extension update paths do not scaffold declared
configuration templates.

Development installs may use symlinks to rendered caches where the selected
integration and platform support them. Integrations that prohibit such
symlinks receive ordinary files instead.

### Enablement and integration changes

Disabled extensions remain installed and are excluded from registry-driven
artifact resolution, hook and event projection, and future integration
registration. Enable and disable update registry state and hook bindings. For
the generic integration, disablement also removes owned invocation artifacts
after proving ownership. Other integrations retain already-generated command
and skill files until an integration switch, uninstall, or other reconciliation
removes them, so those stale files may remain invocable while the extension is
disabled.

An extension install targets the active integration recorded in project state.
Projects predating that state may fall back to detected agent directories;
present but invalid active-integration state fails closed and registers no
agent outputs. Selecting, switching, upgrading, or removing integrations
reconciles enabled extension outputs for the affected active agent through the
integration lifecycle. Those post-commit reconciliation steps are
best-effort and surface warnings rather than rolling back a successful
integration operation.

### Update

Update discovery compares the installed registry version with the winning
install-enabled catalog release and any required bundled copy. It does not
filter candidates for Spec Kit compatibility, so an incompatible release may
still be offered. Exact catalog releases remain bound to the winning catalog
source.

After selection and before mutation, the update command preflights the
replacement archive, including manifest and Spec Kit compatibility checks, and
backs up the extension directory, registry entry, eligible configuration, hook
projection, command files, skills, and symlinks. A failed destructive update
attempts to restore the prior package and all tracked outputs. Backup
directories are unique per attempt; cleanup failures leave an isolated backup
and produce a warning rather than contradicting a committed or restored state.

Update orchestration currently lives in CLI-private
`_command_update_*` modules. It is not a shared typed operation.

### Removal

Removal unregisters tracked command and skill outputs, removes hook bindings,
and deletes the registry entry. By default it copies eligible top-level config
files to `.specify/extensions/.backup/<id>/` before deleting the package.
`--keep-config` leaves those eligible files in the extension directory and
writes a provenance marker so a later install can distinguish intentional
preservation from a partial failed installation.

## Command, skill, hook, and event delivery

Extension command source is agent-neutral Markdown. The active integration's
registrar converts it to the agent's command, recipe, TOML, YAML, or
`SKILL.md` layout, rewrites extension-relative asset paths to the installed
extension directory by default, resolves command references, and records the
generated outputs in `.registry`. Copy-mode skill rendering skips path
rewriting in the body and frontmatter scripts, while still resolving
placeholders; non-skill outputs retain their existing rendering and do not
receive resource copies. The output formats and integration ownership rules are
defined in [Agent Integration Design](integration.md).

Native registration follows the selected integration's output flavor. It
renders primary names and aliases, so integrations whose native command format
is `SKILL.md` create separate primary and alias skill directories. Non-generic
native registration writes its selected destination and may replace an
existing file; the generic integration applies its ownership checks first.

Command-backed integrations configured to use skills take a separate
supplemental path. That path renders only primary commands as
`speckit-<extension>-<command>/SKILL.md`. A normal install skips an existing
unverified skill file or directory, while an expected development symlink or a
forced integration refresh may be replaced.

### Skill resource lifecycle

Resources are copied only when the corresponding `SKILL.md` is written. Native
skill registration copies to primary and alias directories; supplemental skills
render primaries only. Extension-backed skill restoration after preset removal
also uses copy-mode rendering and resource ownership.

| Operation | Resource behavior |
| --- | --- |
| Install / render | Write and record hashes for copies; skip unowned existing destinations with a warning unless forced. |
| Refresh / integration switch or upgrade | Overwrite hash-matching copies; preserve modified recorded copies with a warning unless the user supplies `--force`. |
| Extension removal / update / force reinstall | Remove recorded resources even if edited, but only a path below `<skills directory>/<generated skill name>/`, anchored at a skills directory that `skill_roots` authorizes: every configured integration skills directory, plus earlier generic output directories derived from the recorded `SKILL.md` paths. The registry is project-controlled, so a record elsewhere (for example under `.git` or `src`) is never removed, and a skill name only counts when it is a validated `speckit-` path (a nested alias has several segments). Home paths are removed only under the resolved skills directories of integrations that declare `registrar_config.home_scoped` (as their `SKILL.md` cleanup does), so a moved home directory, or a moved native directory that is no longer configured, leaves its resources in place. Unsafe paths are skipped with a warning. Update and reinstall then install the new set. Update rollback snapshots every recorded resource path from both buckets. |
| Per-agent unregister | Restrict recorded-path cleanup to the agent's currently resolved skills directory, except for `generic` skill cleanup, which also removes recorded resources under earlier `--commands-dir` locations derived from recorded `SKILL.md` paths; records outside those directories remain. |

`skill_roots` in `extensions/_skill_resources.py` is the single answer to which
directories may hold an extension's skills; `SKILL.md` removal, resource
retirement and the update backup all use it and its `skill_name_parts`
validation, and it expresses an already-resolved path (the generic output
directory) below the lexical project root so a project reached through a
symlink is judged the same way.

Resource cleanup itself does not remove unrecorded paths. Native and generic
skill cleanup leaves unrelated files in place, but existing non-generic
supplemental cleanup removes the entire skill directory, including unrecorded
files. A forced render can overwrite an unowned destination, except during
generic `extension add --force`, whose custom-directory preflight admits only
unchanged owned invocations and previously recorded resource paths.

Hooks are declarative AI-agent follow-up instructions, not direct subprocess
execution. `HookExecutor` is a helper API that filters enabled bindings,
evaluates the limited `config.*` and `env.*` condition grammar, orders hooks by
priority, and renders the invocation syntax for the active integration.
`execute_hook()` returns execution metadata; the calling AI agent performs the
command.

The shipped core command templates do not call `HookExecutor`. They read
`.specify/extensions.yml` directly, preserve configured YAML order, skip
disabled hooks, and skip every hook with a non-empty condition rather than
evaluating it. For remaining hooks they emit optional or mandatory agent
instructions, and the active AI agent performs any mandatory command.

Runtime `events` are a distinct mechanism. The events domain validates their
shape, merges enabled extension declarations with integration defaults and
project overrides, and writes supported agent-native event configuration.
Event dispatch resolves the declared command template and may execute its
frontmatter script under the project process user's permissions with path
confinement and timeouts.

## Artifact registration and resolution

Extensions contribute to the same artifact inventory and resolver used by
presets and core assets. For commands, templates, and scripts, the resolution
order is:

1. project overrides;
2. installed presets;
3. enabled extensions in registry priority order; then
4. core assets.

A successfully loaded and validated extension manifest declaration is
authoritative. A declared but missing or unsafe file is not silently replaced
by a conventionally named file. For legacy compatibility, an absent,
unreadable, or invalid manifest reopens conventional lookup, as does a valid
manifest that does not declare the requested artifact. Commands and scripts
are searched under `commands/` and `scripts/`; templates are searched under
`templates/` and at the extension root. Consequently, an undeclared root-level
template can precede a core template.

Extension layers always use `replace` semantics. Artifact listing and info
project their manifest provenance, active stack entry, concrete source path,
and hook bindings without changing resolver behavior. A corrupt extension
registry causes artifact resolution to fail closed.

When the registry is healthy, the legacy resolver also admits safe
unregistered extension directories at default priority `10`. This compatibility
path is not equivalent to installation: it has no lifecycle or generated
output ownership metadata.

## Bundled extensions and bundles

First-party bundled extensions live under `extensions/<id>/` in the source
tree and are copied into `specify_cli/core_pack/extensions/<id>/` when the
wheel is built. Source and packaged lookup use the same asset resolver.
`extensions/catalog.json` advertises bundled identity and version; contract
tests require catalog and manifest versions to agree so updates are neither
hidden nor repeatedly offered.

A Spec Kit bundle may reference an extension component. The bundle installer
delegates to `ExtensionManager` for bundled or catalog installation,
configuration scaffolding, refresh, and removal. Bundles do not define a
second extension format or lifecycle.

## Trust and security boundaries

Extension content is trusted project content once installed. Commands run in
the AI agent's context, and runtime event scripts run with the permissions of
the invoking process. Manifest validation and path confinement reduce unsafe
packaging and output writes; they are not a sandbox.

Network and package trust rules are:

- catalog URLs require HTTPS, including for local development; archive URLs
  retain the loopback HTTP exception;
- catalog redirects are validated at every hop;
- configured authentication providers may add credentials for matching hosts,
  and redirect handling does not forward them to untrusted hosts;
- catalog responses and downloads are size-bounded;
- archives reject traversal, links, and unsupported layouts during extraction;
- a catalog `sha256`, when present, must match the downloaded archive;
- direct URL installation is default-deny and requires interactive
  confirmation or the explicit initialization trust flag; and
- catalog `install_allowed` controls whether metadata is an install source,
  but does not certify extension safety.

Guarded archive, package, integration, removal, and refresh paths validate
containment or prove ownership with registry records, generated frontmatter,
hashes, or expected symlink targets before mutating user-adjacent artifacts.
This is not a universal property of registry persistence:
`ExtensionRegistry._save()` does not itself validate containment of the
`.specify/extensions` root. Without an active integration file-change observer,
a symlinked root is followed and `.registry` can be written outside the
project.

## Failure and transactional guarantees

Expected manifest, compatibility, catalog, and lifecycle failures use
`ValidationError`, `CompatibilityError`, or `ExtensionError`; CLI adapters map
them to user-facing messages and non-zero exits.

The implementation provides targeted transactional guarantees rather than one
global filesystem transaction:

- manifest, compatibility, priority, namespace, conflict, generic
  active-output, `.extensionignore` loading, and declared skill-resource
  checks precede destructive force removal;
- kept configuration is durably staged and restored across copy failures and
  interrupted retries;
- generic integration registration rolls back generated outputs, hooks, and
  registry state on commit failure;
- update backs up every tracked lifecycle surface before mutation and restores
  it on failure; and
- corrupted registries fail closed in artifact resolution even though registry
  construction normalizes malformed content so repair-oriented lifecycle
  commands can continue.

Best-effort cleanup may leave backups or caches after a successful commit or
rollback. Such leftovers are not treated as active extension state.

## Supported external surfaces

The supported extension surfaces are:

- `specify extension ...` and `specify extension catalog ...`;
- repeated `specify init --extension ...` inputs;
- extension components in bundle manifests;
- `specify artifact list`, `info`, and `lookup` for composed extension
  contributions;
- installed command or skill outputs consumed through the selected agent
  integration; and
- the declarative `extension.yml` package format.

Extension lifecycle operations do not currently have shared typed application
operations or first-class MCP adapters. The experimental MCP server registers
version and artifact tools; its artifact list and info tools can report
extension contributions, but extension add, update, remove, enablement,
catalog, and configuration lifecycle remain CLI-only. This is the implemented
boundary, independent of the broader adapter rules in
[the MCP design](mcp.md).

The Python classes in `specify_cli.extensions` are internal domain APIs used by
Spec Kit itself. They are not a separately versioned third-party SDK.

## Non-goals

The implemented extension system does not:

- execute arbitrary Python plugins from extension packages;
- sandbox command prompts or event scripts;
- treat catalog inclusion as a security endorsement;
- allow extensions to replace core CLI or MCP registration;
- define preset-style append, prepend, or wrap composition strategies;
- install dependencies or arbitrary tools declared in manifest metadata;
- make every manifest metadata field an enforced runtime contract; or
- guarantee all lifecycle operations are globally atomic across every
  filesystem and agent integration.


===== ARQUIVO: design/file-helper.md =====
# Scoped FileHelper and project policy

`specify_cli.file_helper.FileHelper` owns filesystem operations under one
explicitly established root. Project-command boundaries now validate persisted
policy, and init-options bootstrap I/O uses the helper. Other existing command
filesystem operations are **not yet migrated**: loading policy alone does not
enforce symlink behavior on those operations. Shared infrastructure uses the
helper for atomic script, template, and managed `.gitignore` content writes;
other shared infrastructure operations, registration, managed storage, catalogs,
scripts and runtime operations retain their existing behavior until their
dependent migration stages.

Only `specify init --allow-symlinks` exposes the setting; init defaults to deny
and persists the literal JSON boolean `allow_symlinks` in
`.specify/init-options.json`. Re-init without the flag records `false`.
Other project-scoped commands validate the selected project's current
configuration each invocation, including successive invocations in one process.
No global flag, per-command override, mutable global policy, or cache is used.
Projectless help/version/tool operations do not require configuration.
`check` is an optional project consumer: it validates any present policy at its
selected cwd/override boundary before loading installed integrations or checking
tools, but still permits a missing project marker or configuration in cwd.
Existing resolution rules, including `SPECIFY_INIT_DIR`, bundle ancestor search,
direct workflow-file roots and explicit init targets, determine which root is
checked; policy loading does not add ancestor discovery.
Event execution retains its cwd-only selection and does not acquire an
override or project-marker requirement; it preflights any present cwd policy
before invoking handlers. Bundle ancestor search continues only when a marker
is genuinely absent. A nearer forbidden/present invalid `.specify` entry fails
at that candidate rather than selecting an ancestor or initializing elsewhere.

Missing configuration or a missing key means deny. Only literal JSON
`true`/`false` values are valid. Invalid JSON, non-object documents, invalid
encoding, unreadable files and invalid values fail explicitly before mutations
at the project boundary. Dangling configuration links are present forbidden
entries, not missing defaults.

Configuration bootstrap reads **and writes** always use a deny-mode helper,
even when stored operational policy or the init flag allows symlinks.
`.specify` and `init-options.json` below the trusted project root must not be
links or unsupported reparse points. Root/OS aliases retain the foundation's
trusted-boundary treatment. For a new init root, `prepare_init_root` creates its
missing suffix using a deny-mode helper rooted at the nearest existing parent;
an existing explicitly supplied root alias is trusted. `preflight_init_root`
validates the original requested spelling without creating a root, including
missing-parent traversal and dangling-parent evidence before canonicalization.
Before presence probes, every prefix preceding `..` must be an existing
directory: Windows can otherwise fold `missing/../existing` into an apparently
existing target. Valid existing-directory/root-alias traversal remains trusted;
prefix permission and other I/O failures remain explicit errors.
Init's external-adapter lifecycle validates existing target policy before
reading integration records, loading adapters or preparing catalog packages.
When that lifecycle requires a
transaction, it creates the target under the existing lock using the original
requested spelling and `prepare_init_root`, before invoking the inner handler.
The recorded pre-transaction directory state retains that spelling, so a newly
created root does not become a spurious existing-directory conflict. Lock,
journal and handler operations retain their canonical project identity after
the original spelling has been validated.

## Policy handoff for dependent migrations

`specify_cli._file_policy.read_project_options(root)` is the strict bootstrap
reader; it is separate from the legacy tolerant `load_init_options` library
API. `project_files(root)` reads policy afresh and returns an immutable
`FileHelper(root, allow_symlinks=...)`. Pass that returned operation owner
explicitly to domain consumers; do not reconstruct a default helper and lose
the policy. `specify_cli._project.resolve_specify_project_files()` performs the
normal existing-project resolution and returns the same handoff for new CLI
adapters. Commands using another established root call `project_files` on
their actually selected root. Retain a helper only for the current operation;
a later invocation resolves a new helper, so manual edits take effect. Use the
returned owner as a context manager, or call `close()` in the owner's cleanup
path, to release retained root handles at that operation boundary.

The `specify_cli.integration_state` helpers are an explicit managed-metadata
exception to this handoff. Their reads and writes of `.specify/integration.json`
always use deny mode, including contained links when `allow_symlinks` is true.
This preserves the
[integration lifecycle's restriction](integration.md#storage-loading-and-lifecycle)
against symlinked write destinations before snapshotting and mutation.
This guarantee does not cover unmigrated consumers such as
`bundles.project.active_integration`, whose containment-checked reads can still
follow contained state-file links.

The shared CLI resolver and bundle ancestor search use a deny-mode FileHelper
probe for the `.specify` marker. Their Path-returning resolvers preflight
policy without changing their return type or domain constructors. They do not
implicitly equip unmigrated domain consumers with an operation helper. Failures
are translated into existing
command diagnostics, with a single `{"error": "..."}` on stderr and empty
stdout for JSON policy failures; artifact/list surfaces preserve their error
envelope contracts. Artifact list/info validate their explicit project roots in
the shared application operations, so CLI and MCP peer adapters share the same
policy semantics while retaining their own error envelopes.

`save_project_options` and the compatibility `save_init_options` writer use
deny-mode bootstrap I/O. Init merges its owned settings into existing valid
options, preserving unrelated fields. Integration option update/clear/version
paths use the strict reader and retain `allow_symlinks`. Unmigrated tolerant
library readers keep their existing missing/malformed fallback contracts.
Configuration writers validate their deny-mode destination before the existing
file-change observer snapshots it, then retain the before/after observer hooks
around the write. Downstream init failures therefore remain covered by the
existing lifecycle rollback, including prior policy and unrelated options.

```python
from specify_cli.file_helper import FileHelper

with FileHelper(project_root) as files:  # deny symlinks by default
    files.mkdir("generated", exist_ok=True)
    files.create_text("generated/config.txt", "initial\n")
    files.write_text("generated/config.txt", "updated\n")
    content = files.read_text("generated/config.txt")
    files.delete("generated", recursive=True)
```

## Boundary and policy

Each helper has a frozen root and `allow_symlinks` setting. Relative operation
paths are root-relative. Absolute paths must be beneath the supplied root or
its canonical equivalent. User operation paths containing `..` are rejected
in their root-relative suffix rather than normalized before inspection. A
caller-established root spelling may itself contain `..`; absolute operation
paths derived from that exact supplied root prefix are supported. Only that
trusted prefix is removed before checking operation components, without
lexically collapsing the root or ignoring traversal in the remaining suffix.
Link targets may contain `..`, but
are walked component by component and may not leave the root, even temporarily.
Windows rooted-but-not-absolute paths (`/outside/file`, `\outside\file`) and
drive-relative paths (`C:outside/file`, `C:`) are rejected for both operation
paths and link targets. They are not root-relative: joining them can reset the
root or drive. Fully absolute paths still require scoped root matching.
For Windows containment comparisons, extended-length drive and UNC spellings
(`\\?\D:\project\file`, `\\?\UNC\server\share\project\file`) are compared with
their ordinary equivalents on both the target and root sides. This does not
resolve links or collapse `..`: accessed hierarchy evidence is retained for
the component walk. The UNC namespace marker is matched case-insensitively,
while the remaining path's original spelling is preserved. External targets,
ambiguous rooted-relative paths, and
unsupported device namespaces are still rejected. POSIX filenames are not
reinterpreted as Windows path spellings.

The caller must establish a trusted, existing directory root. Its alias is
resolved once, including OS and worktree aliases; the root itself and OS
ancestors above it are not subjected to the traversal policy. Thus explicitly
establishing a linked directory as a root trusts that alias even in deny mode.
Links *below* that boundary are checked in both the original accessed path and
any followed target hierarchy. An unrelated project symlink does not prevent
an operation. A helper cannot cross to another root; callers establish separate
helpers for independent project/source/managed boundaries.

On supported deletion backends, construction retains a handle to the canonical
root until `close()` or context-manager exit. Keeping the original directory open
prevents its identity from being reused for a different directory while the
helper is alive; stored device/inode numbers alone are not the binding. On POSIX,
the handle uses search-only access where available. On Windows, construction
requests only root metadata access (`FILE_READ_ATTRIBUTES`) and permits delete
sharing; it does not request directory-list access on the canonical ancestors.
The retained reference selects a tagged identity scheme from that handle.
The full 128-bit `FileIdInfo` identity is preferred. If that query reports
`ERROR_INVALID_FUNCTION`, `ERROR_NOT_SUPPORTED`, or `ERROR_INVALID_PARAMETER`,
or returns an all-zero ID, the helper queries the opened volume's filesystem
and uses `GetFileInformationByHandle`'s volume serial plus nonzero 64-bit file
index only for FAT, FAT32, exFAT, or NTFS. The volume query is handle-relative
and works through the filesystem driver rather than a pathname-based volume
lookup, including when a network driver exposes the necessary information.
ReFS and unrecognized filesystems do not fall back to potentially ambiguous
64-bit indexes. Access-denied, sharing, and other unrelated errors still
propagate rather than selecting a weaker identity.
Before accepting it, construction compares Python-native metadata obtained from
the acquired handle with the initially observed root metadata. This comparison
does not reopen the root pathname, so replacement followed by restoration cannot
substitute a different retained object. The metadata query uses a temporary
non-inheritable duplicate and leaves the original reference open.
If that reference or identity query is unavailable, the native capability error
is deferred to `delete()` rather than preventing ordinary read/write operations.
The cached error remains traceback-free; each failed deletion raises an
independent shallow copy retaining the native error type and filesystem details.

Windows deletion separately pins the canonical ancestry through the drive/share
root without delete sharing, then queries both that root handle and the retained
reference using the already selected scheme. It compares their live identities,
not a cached legacy index: FAT IDs can change after renaming. It neither
renegotiates identity schemes mid-operation nor compares identities from
different schemes. Those operation-time handles require both
`FILE_LIST_DIRECTORY` and `FILE_READ_ATTRIBUTES` on every canonical ancestor,
including those above the helper root, and reject reparse points. An ACL allowing
traversal but not listing can therefore prevent deletion while still allowing
bootstrap reads. Windows deletion also retains non-reparse handles to accessed
parent directories throughout link resolution, before classifying child entries
or reading link targets. Each child is opened relative to its native parent
handle, not by reconstructing an absolute pathname. Metadata and symbolic-link
targets are read from opened leaf handles; directory names are enumerated from
the directory handle. Relative native opens request both
`FILE_SYNCHRONOUS_IO_NONALERT` and `SYNCHRONIZE`, including directories, so
enumeration cannot consume a buffer before a pending directory query completes.
These accessed directories also require
directory-list/read-attribute access. The resolution handles are released after
selection; native mutation parents and root ancestry remain retained during
preflight and removal. Directory sharing locks alone do not prevent in-place
reparse changes: handle-relative operations retain the opened directory object
instead of following its changed pathname. These locks are released at the end of
deletion; the metadata-only reference remains until the helper closes. Automatic
finalization is a compatibility fallback, not a substitute for deterministic
cleanup. Bootstrap configuration and managed integration-state consumers close
their own helpers explicitly. Installed-workflow listing also closes its
`project_files()` owner on every validation, registry-read, and successful exit;
other consumers receiving `project_files()` own its lifetime.
Pinning the root does not make other pathname-based operations
descriptor-relative or change their documented concurrency limitations.

| Operation | Default deny | Explicit allow |
|---|---|---|
| Read file | Reject accessed parent or leaf links | Follow only existing contained regular-file targets |
| Create directory | Reject accessed links before creating parents | Follow contained directory links; reject dangling targets |
| Exclusively create file | Reject accessed links | Follow contained parents; reject an existing leaf without opening its target |
| Atomic write/upsert | Reject accessed links | Replace the resolved regular-file target and preserve every link |
| Non-atomic text overwrite/upsert | Reject accessed links | Update the resolved regular-file target in place and preserve every link |
| Delete leaf link | Reject without mutation | Unlink the link, including dangling, cyclic, or external-target links |
| Delete through linked parent | Reject without mutation | Delete the contained target entry, leaving the parent link intact |
| Recursive delete | Preflight all descendants and reject any link before mutation | Preflight all descendants; unlink links without traversing their targets |
| Create symlink | Reject | Require an existing contained file/directory target |

## API and failures

- `close()` releases the helper's retained root handles and is idempotent.
  `with FileHelper(...) as files:` closes on both success and failure. Operations
  on an explicitly closed helper raise `FileHelperError`.
- `mkdir(path, parents=False, exist_ok=False)` creates directories.
- `directory_exists(path)` checks for a directory under the helper's link
  policy. A missing path returns false; regular and special files raise
  `NotADirectoryError`. Denied links and unsupported reparse points retain
  their policy errors rather than appearing absent.
- `iterdir(path, select=None)` enumerates the selected directory's immediate
  entries in deterministic name order. The optional caller-supplied predicate
  receives each bare name before its entry is inspected. Only included entries
  are validated, and omitting the predicate includes every entry. The directory
  being listed always undergoes the helper's normal path validation. Returned
  paths preserve the supplied absolute directory spelling; relative inputs
  are returned beneath the original spelling of `root`.
- `move_noreplace(source, destination)` atomically moves a staged regular file or
  directory on the same filesystem, without clobbering a destination that
  exists or appears after validation. It uses no-clobber rename on macOS,
  Linux, and Windows; if the primitive is unavailable, the operation fails
  rather than falling back to an overwriting rename. Path validation remains
  pathname-based; atomicity does not extend to parent directory changes.
  Callers own overwrite and rollback policy.
- `temporary_directory(parent, prefix="speckit-")` is an in-root staging
  context manager beneath an existing directory. `prefix` is a name fragment,
  not a path. If both the body and cleanup fail, the body exception propagates
  with cleanup details attached as a note. The yielded path uses the same
  spelling rule as `iterdir`; cleanup uses the resolved staging location.
- `read_bytes(path)` / `read_text(path, encoding="utf-8")` read regular files.
- `stat(path)` returns the metadata of an existing entry after the normal policy
  walk: allowed contained links, including a leaf link, are resolved, and the
  resolved entry itself is not followed. On both POSIX and Windows the entry is
  queried relative to its parent directory once that directory is opened through
  the anchored hierarchy (`dir_fd` on POSIX; native parent-relative handle
  open on Windows without following a leaf link, rejecting non-symlink reparse
  points), so a parent swapped or given an attribute-only reparse update after
  opening cannot redirect the query. The root itself is queried without
  following a link, so a root replaced by a link after construction is not
  followed. Missing entries raise `FileNotFoundError`. It is a
  point-in-time query, not an anchor: callers that act on the result must
  re-check identity on the descriptor they act through.
- `create_bytes(path, content, mode=0o644)` / `create_text(...)` exclusively
  create files with existing parents. A no-follow `lstat` preflight rejects
  existing leaves, including dangling links, before opening the destination.
  This avoids target creation on backends that follow dangling links despite
  exclusive-open flags. `O_EXCL` and `O_NOFOLLOW` (where available) remain in use;
  the policy-resolved parent hierarchy is anchored through creation. POSIX
  opens each resolved directory without following links and creates the leaf
  relative to the final directory descriptor. Search-only handles (`O_PATH`
  or `O_SEARCH`, where available) avoid adding a directory-read permission
  requirement; macOS uses the native `O_SEARCH` value when an older Python
  build does not expose it. Traversal closes each previous parent after opening
  its child, keeping the number of live directory descriptors independent of
  path depth.
  Windows pins the canonical root and every resolved parent with non-reparse
  handles withholding delete sharing. Each anchored directory must permit
  `FILE_LIST_DIRECTORY` and `FILE_READ_ATTRIBUTES` access. An ACL that permits
  creating files but denies directory listing can therefore cause creation to
  fail before opening the leaf.
  Allowed contained parent links and trusted root aliases are resolved before
  anchoring; they are not banned. Parents must already exist, and the supplied
  mode remains filtered by the process umask. Unsupported anchoring primitives
  fail explicitly rather than falling back to unanchored creation.
- `write_bytes(path, content, mode=0o644)` / `write_text(...)` atomically
  create or update files with existing parents. Text variants also accept
  `encoding="utf-8"`. A short, exclusively created sibling stages the write.
  If the staging path exceeds a path limit, POSIX retries with a random sibling
  opened relative to the parent directory where supported. Windows retries
  with an extended path only if it identifies the validated parent. Both keep
  the stage directly in the destination directory for normal inheritance and
  do not require subdirectory creation.
  On POSIX, the initial mode is restricted to the requested owner read/write
  bits and filtered by the process umask. After writing, the supplied mode is
  applied with `chmod` using the platform's supported semantics. Metadata and
  hard-link identity are not preserved. Atomic means same-filesystem
  replacement with `os.replace`, not crash durability or protection from
  concurrent path changes.
- `overwrite_text(path, content, encoding="utf-8")` is a **non-atomic** text
  upsert with existing parents, used for configuration compatibility. It uses
  the same accessed-path/link/containment checks as other operations, follows
  only allowed existing contained file targets, and preserves link chains and
  the target inode (including hard-link identity and permissions). New files
  use `0o666` filtered by the process umask; text encoding and native newline
  translation match the previous configuration writer. An encoding or I/O
  failure propagates, and a write failure can leave truncated/partial content.
  This is not hard-link confinement: a hard-linked alias can observe updates.
  After policy resolution, POSIX opens each resolved directory relative to an
  already-open parent descriptor with no-follow flags, using search/path-only
  access where supported so unreadable but searchable parents remain usable,
  and closes the previous directory after opening its child. Descriptor usage
  stays bounded independently of path depth. It then opens the leaf without
  truncation. Windows pins the canonical root and every resolved parent with
  non-reparse handles withholding delete sharing. Each anchored directory must
  permit `FILE_LIST_DIRECTORY` and `FILE_READ_ATTRIBUTES` access. An ACL that
  permits file writing but denies directory listing can therefore cause an
  overwrite to fail before opening the leaf. Existing non-reparse leaves are
  opened without truncation. For a missing leaf, an empty, randomly named
  CRT-created probe in an independently owned runtime temporary directory
  captures the masked creation attributes without changing the process mask. This scratch root is
  pinned separately, contains no project data, and is removed before native
  no-follow exclusive creation of the destination. No disposable sibling is
  created in the project, so destination creation does not require project
  deletion rights. Runtime temporary-storage failures remain explicit errors.
  A leaf introduced between these calls causes an explicit creation error.
  The opened leaf remains held through text I/O. Both paths check the opened
  file type before truncating that same descriptor. On POSIX, an exchanged
  parent cannot redirect creation or truncation through a new link. Allowed
  links are still resolved by the normal policy walk; the anchored traversal
  operates on their resolved target, not on the original link spelling.
  Windows creation also honors the CRT process mask: masking the owner-write
  bit creates a read-only file, matching native text creation, without changing
  the attributes of an existing file.
- `open_rewrite(path)` is a context manager yielding a blocking, binary,
  writable descriptor on an existing regular file at offset 0, for in-place byte
  rewrites that must keep the file's identity, owner, permission bits, ACL and
  hard links. POSIX may clear the set-user-ID and set-group-ID bits when the
  caller writes or truncates through it, as for any unprivileged write; the
  helper keeps that OS behaviour and does not restore them. It anchors the
  resolved parent hierarchy and opens the non-truncating leaf relative to its
  parent on both POSIX (`dir_fd`) and Windows (`NtCreateFile` relative to the
  pinned `FILE_TRAVERSE` / `FILE_READ_ATTRIBUTES` parent handle with
  `OBJ_DONT_REPARSE`), and never creates: POSIX omits `O_CREAT` and Windows uses
  `FILE_OPEN` without creation fallback, so a leaf removed after resolution
  raises `FileNotFoundError`. The opened file type is
  checked with `fstat` before the descriptor is yielded. The helper closes the
  descriptor on exit, so callers must not close it; wrap it with
  `closefd=False`. Writing, truncating, flushing and any rollback belong to the
  caller; nothing is written or truncated by the helper. There is no newline
  translation on either platform.
- `rewrite_descriptor(fd, content)` (static) replaces the whole content of an
  open descriptor. It is intended only for descriptors returned by
  `open_rewrite`, and does not check where a descriptor came from. It seeks to
  offset 0, writes every byte (retrying short writes), truncates to the new
  length after writing, then `fsync`s, adding `F_FULLFSYNC` on macOS where the
  filesystem supports it. On POSIX only, an append-mode descriptor is refused
  (`EINVAL`) before anything is written, since its writes ignore the seek and
  the truncate would cut them off. Windows has no such check. Like any write,
  it may clear the set-user-ID and set-group-ID bits on POSIX, and they are not
  restored. A failure can leave partial content; restoring it is the caller's
  job.
- `delete(path, recursive=False)` unlinks files/links or removes directories.
  Nonrecursive directory deletion requires an empty directory. The established
  root cannot be deleted. Recursive enumeration and each removal use anchored
  directories. Each deletion borrows the root handle retained at construction,
  checks the currently named root for replacement, and uses that original anchor through
  preflight and all removals. POSIX uses this retained root for component
  classification, link-target reads and resolution, recursive preflight, and
  per-entry revalidation, as well as descriptor-relative enumeration and
  `unlink`/`rmdir`. Canonical pathnames identify root-relative entries but are not
  reopened for metadata or link resolution. Windows verifies the full canonical
  ancestry during root acquisition and then carries native directory handles
  through child opens, metadata queries, link-target reads, and enumeration.
  Removal opens the leaf itself with `DELETE` access and marks that same handle
  with `FileDispositionInfo`; it does not call pathname `unlink` or `rmdir`.
  This does not change the trusted treatment of aliases resolved
  at root establishment. Allowed contained parent links are resolved within the
  retained boundary, and leaf links are still unlinked rather than followed.
  Platforms lacking the required directory-descriptor operations fail with
  `ENOTSUP`, not pathname-only deletion.
  POSIX traversal and removal use search/path-only descriptors (`O_SEARCH` or
  `O_PATH`) where available, including Darwin's native `O_SEARCH` value on Python
  builds that do not expose it, so known entries in write-and-execute-only parents
  can still be removed. Read-capable descriptors are requested only for directories
  being enumerated; systems without search/path-only flags retain read-capable
  traversal. Recursive enumeration still requires directory read permission, and
  removal still requires the operating system's normal directory permissions.
  Preflight opens the enumerated child directly as readable, relative to its
  anchored parent, without a search-only open or `"."` reopening first. An empty
  readable directory therefore does not need its own search permission to be
  removed; accessing children in a nonempty directory still requires search
  permission. The parent still needs the permissions required to remove its
  directory entry.
  On systems using the read-capable fallback, root establishment also requires
  read permission on the root.
  POSIX component resolution and final parent anchoring retain only the current
  traversal descriptor, opening its child before releasing the preceding one.
  Their live descriptor count is bounded independently of operation-path depth,
  in addition to the helper's retained root. Link-target jumps and `..` are
  re-anchored through that root rather than following an opened directory's
  physical parent after a rename. Windows retains native directory handles for
  its child-relative traversal, including during recursive preflight and removal.
  POSIX recursive preflight and mutation use explicit worklists and separate
  eight-directory handle caches. The selected parent and established root remain
  anchored outside those caches. An uncached parent is reacquired component by
  component from the nearest retained prefix with no-follow flags, releasing
  least-recently-used handles as the cache fills. Removed directories are evicted,
  and preflight handles are not reused for mutation. Live descriptors are bounded
  independently of recursive depth, including transient opens and enumeration;
  worklist and complete-plan memory still scale with the selected tree.
  Reacquiring evicted prefixes trades additional opens for that fixed handle
  budget. Total opens can grow with the sum of visited path lengths, rather than
  being unconditionally linear in the directory count. Windows retains its
  native-handle traversal instead of evicting handles needed for child-relative
  operations. The complete plan is still preflighted before any removal.
- `symlink(target, path)` creates a link exclusively. Relative targets are
  interpreted relative to the link parent, not the helper root.

`SymlinkDeniedError`, `PathEscapeError`, and `UnsupportedPathError` derive from
`FileHelperError` and describe policy failures. Missing paths (including
dangling read/update targets), permissions, existing exclusive-create
destinations, non-directory parents, and OS I/O failures retain native Python
exceptions. Nothing prints, warns-and-skips, or exits the CLI. Callers own
translation into their normal command error envelopes.

Only regular files, directories, and explicitly allowed symlinks are supported.
Below the established root, Windows directory junctions and other non-symlink
reparse entries are unsupported and rejected with `UnsupportedPathError` in
**both** policy modes. This includes contained junctions, leaf deletion, and
recursive deletion: preflight rejects them without traversing or removing
them. `allow_symlinks=True` does not authorize junction traversal or deletion.
The trusted root alias boundary may itself resolve through a junction just as
it may through a symlink; this does not authorize junctions below that root.
Read/update cycles and excessive link chains fail explicitly. A recursive
delete includes the entire selected tree; there is no exclusion filter in this
foundation. Future operations with exclusions must inspect only included
entries, not reject a whole project for excluded/unrelated links.

## Safety limits and migration

POSIX reads, exclusive file creation, and text overwrites share one parent
directory walk for capability checks, search flags, no-follow traversal, and
descriptor cleanup. Leaf open flags, file-type validation, and truncation
remain operation-specific.

Reads resolve supported contained links under the existing policy, then open
the resolved hierarchy without following substituted links. POSIX reads use
descriptor-relative directory traversal with `O_DIRECTORY` and `O_NOFOLLOW`.
Directory descriptors use `O_SEARCH` or `O_PATH` where available so searchable
directories need not be listable, including Darwin's native `O_SEARCH` value
when a Python build uses an older SDK that omits the constant. Each superseded
parent is closed as soon as its child is open. The leaf uses `O_NOFOLLOW` and
`O_NONBLOCK`. Windows reads open the canonical root with `FILE_TRAVERSE` and
`FILE_READ_ATTRIBUTES`, then open each resolved child relative to its validated
parent handle with `NtCreateFile`. Directory opens do not request enumeration
access. Relative opens prevent an in-place junction change on an already-open
parent from redirecting the next open; write-sharing restrictions alone cannot
prevent attribute-only reparse updates. Each new handle rejects reparse points,
and handles withhold delete sharing. Reads duplicate the validated leaf handle
into an independently owned descriptor, never reopen its pathname.
Both paths validate the opened file with `fstat` before reading its descriptor,
and release all handles on success or failure. Windows child-open ABI
structures and pointer types are initialized lazily in a Windows-only module
and reused through Python's import cache. This avoids type retention in older
supported Python versions without requiring `ctypes` for POSIX startup.
Handle values and path buffers remain operation-local. Platforms without the
required safe-open primitives fail explicitly rather than fall back to
unchecked pathname reads. A concurrent replacement can fail the read or leave
it reading the already-open original file, but cannot redirect it through a
substituted symlink. This does not freeze file contents against in-place edits.

Preflight detects static policy failures before recursive deletion or parent
creation. Atomic writes recheck the original path before replacement, and
deletion rechecks each accessed entry. Deletion also anchors directory
enumeration and removal so exchanging an accessed parent for a link cannot
redirect those operations. Reopening the absolute root pathname for each entry is
avoided; the established root handle is never rebound to a replacement, even if
device/inode values are reused. POSIX removal stays attached to
the opened directory even if that directory is renamed; validation continues to
inspect that same directory tree. Windows prevents ancestor renames while handles
are held. Concurrent changes may still cause deletion to fail or leave
partial results, and preflight is not a transaction or an immutable tree snapshot.
POSIX leaf removal acts on the current entry in the anchored parent; Windows
removal acts on its opened leaf handle. No operation is a general race-free
sandbox. For operations that still
use validated paths (reads, directory creation, atomic writes, and symlink
creation), portable path checks are **not**
a race-free sandbox: another process can exchange parents or entries between
checks and syscalls, and an I/O failure during mutation can leave partial
results. Protect against concurrent untrusted mutation separately.
Exclusive file creation anchors its resolved parent hierarchy as described
above. On POSIX, renaming an opened directory does not redirect creation to
its replacement: creation stays with the opened directory, even if it is
renamed out of the root. This is not a guarantee of stable namespace membership
under concurrent renames, nor does parent anchoring make every leaf preflight
atomic with the subsequent open.
On Windows, exclusive creation and text overwrite still open their leaf by
pathname after pinning the parent hierarchy. Attribute-only reparse updates
can redirect those opens; they do not have the read path's parent-relative
handle protection. `stat` and `open_rewrite` open each parent and their leaf
relative to the pinned parent handle, matching the read path's protection
against parent swaps and attribute-only reparse updates.
The helper does not constrain subprocesses or third-party code.

Shared infrastructure content writes always use deny mode. The caller retains
its destination preflight, warning/skip decisions, script modes, and file-change
hooks. Development-mode link creation is unchanged. Migrate one owned operation
boundary at a time, carrying original paths and an explicit root/policy into
the helper before any early resolution.
Linked command directories and development-mode registration remain dependent
stages. Tree copying is deferred: install callers must retain selection of
included entries and establish separate trusted source and destination
boundaries. Non-atomic configuration writes preserve legacy metadata semantics.
`overwrite_text` keeps the resolved directory/file objects open, but does not
freeze directory membership on POSIX: an opened directory or file may be
renamed, and the operation continues against that opened object. The trusted
root's OS ancestors remain outside the helper's policy boundary. This is not
a general sandbox against concurrent namespace changes or hard-linked aliases.
Platforms without the required descriptor/handle primitives fail explicitly
rather than falling back to path-based overwrite.

Windows path classification and directory-mode reparse rejection have portable
regression tests. Native Windows path and junction tests also exist and are
skipped on other hosts; running the portable cases on macOS does not validate
Windows filesystem syscalls or junction behavior. Deletion replacement tests
exercise swaps at enumeration and removal boundaries on the native host; Windows
handle-sharing behavior requires a native Windows run. Exclusive-creation tests
cover parent replacement before anchoring and at the final open, along with
native Windows parent-handle pinning and portable handle-lifetime checks;
portable checks do not substitute for native Windows execution.

### Migration guard

The lint job runs `.github/scripts/check_file_helper_migration.py` against
changed Python files in `src/specify_cli`. It reports new or edited direct
filesystem call sites and unchanged call sites newly identifiable as direct
I/O. Pull requests are checked against the first parent of the checked-out
merge commit, so changes already on the base branch are not attributed to the
pull request. The guard recognizes known standard-library I/O functions and
locally traceable `pathlib` receivers; method names alone do not establish
filesystem I/O.
This is not runtime enforcement or whole-program type inference.

Only three modules are exempt: `file_helper.py` implements the primitives,
`_file_handles.py` provides native filesystem operations, `_file_policy.py`
establishes trusted roots and bootstraps policy. The deny-mode policy for
`integration_state.py` does not exempt it from this guard. Existing direct calls
elsewhere are not exempt when their call sites change.


===== ARQUIVO: design/integration.md =====
# Agent Integration Design

Integrations adapt the shared Spec Kit processes to an AI coding agent. Their
**availability** (built-in, generic, or catalog-only) is separate from their
**output format** (commands, recipes, skills, or a custom layout). The Python
integration registry owns installation behavior; catalogs provide discovery,
not executable integration implementations. Trusted external adapter packages
are installed separately and loaded into that registry for their project.

## Availability

| Route | What ships | How users get it |
|---|---|---|
| Built-in | A registered class under `src/specify_cli/integrations/` and, for discovery, an entry in `integrations/catalog.json` | `specify init my-project --integration copilot` or, in an initialized project, `specify integration install copilot` |
| Generic | The registered `generic` integration, with a user-supplied `--commands-dir` and optional `--skills` | `specify init my-project --integration generic --integration-options="--commands-dir .agent/commands"` |
| External | A catalog entry pointing to an adapter archive | Register a trusted catalog, review the adapter, then `specify integration install sample-agent` |
| Community discovery | Metadata in the default `integrations/catalog.community.json` | Discover with `specify integration list --catalog` or `search`; review its source before configuring an install-enabled catalog |

The default community catalog is discovery-only. Listing, searching, or
fetching catalog metadata never imports catalog code. An install-enabled
catalog permits download, not execution without consent: installation prompts
before downloading/importing an adapter, or accepts explicit
`--trust-integration` authorization. Users must review external code; a catalog
listing is not a code audit or security endorsement.

## Built-in contract

Each built-in agent has one Python-safe subpackage: `copilot` lives in
`src/specify_cli/integrations/copilot/` and exposes `CopilotIntegration`.
Hyphenated keys use underscores in package names. Its class declares:

- `key`: unique user-facing identifier. CLI-backed integrations normally use
  the executable name: tool checks use the key and runtime dispatch defaults
  to it. Agents with a different executable must handle both paths explicitly;
  IDE-only agents use their canonical identifier.
- `config`: agent name, folder, commands subdirectory, install URL, and
  `requires_cli`.
- `registrar_config`: output directory, format, argument placeholder, and
  file extension.

Import and `_register()` the class in `src/specify_cli/integrations/__init__.py`
(both lists alphabetically). This registry is the source of built-in Python
integration behavior. If the agent supports non-interactive workflows, implement
`build_exec_args()` with the full base signature. The `reasoning_effort` and
`context_size` keywords are required only for the settings it translates; accept
an untranslated one only to reject it through `check_dispatch_settings()` (see
[Per-step dispatch settings](#per-step-dispatch-settings)). `options()`
declares install-time `--integration-options`, not per-workflow runtime options.
Agent-specific native events can be declared on the integration. Set
`multi_install_safe = True` only when the integration emits no files or uses a
static, non-overlapping agent root and command directory; shared dynamic paths
are not safe by default.

### Per-step dispatch settings

Workflow `command` and `prompt` steps can request the settings in
`DISPATCH_SETTINGS` (`reasoning_effort`, then `context_size`) for one CLI
invocation. Values are opaque strings whose meaning belongs to the agent's CLI.
Prompt steps pass requested settings to `build_exec_args()`. Command steps pass
them to `dispatch_command()`, whose base implementation forwards only the
requested keywords to `build_exec_args()`. The *receiving method* is therefore
`build_exec_args()`, or `dispatch_command()` for a command step when the
integration overrides it.

Built-in integrations and external adapters opt in per setting with these
`specify_cli.integrations.base` APIs:

- `supported_dispatch_settings`: a `frozenset` of the settings the integration
  translates. Declare it on the class that implements the receiving method.
  `effective_dispatch_settings()` reads the declaration from that class only:
  a subclass that inherits the method inherits support, but a subclass that
  overrides it must declare support again. A declaration on any other class,
  or one that is not a set or frozenset, declares nothing.
- `reasoning_effort` and `context_size` keywords: the receiving method accepts
  one, defaulting to `None`, for each declared setting. Hosts pass a keyword
  only when a step sets that setting, so calls without settings are unchanged.
  Treat any value other than `None` as requested; hosts never pass `""`.
  Translate the value into CLI arguments placed after those from
  `SPECKIT_INTEGRATION_<KEY>_EXTRA_ARGS`, and do not pass it on:
  `IntegrationBase.build_exec_args()` and the format-base builders translate
  neither setting and raise `DispatchSettingsError` rather than drop a value.
- `validate_dispatch_setting(name, value)`: an optional per-setting hook that
  the gate calls before anything runs. The default accepts every value; raise
  `ValueError` to reject a value the CLI would ignore or misread, and the host
  attributes the failure to that setting. If the receiving method itself must
  reject a setting, raise `DispatchSettingsError` with `setting`; without it,
  the step error lists every requested setting with its source. Keep the value
  out of either error's message: it can come from captured output, which Spec
  Kit does not print to the terminal or write to `log.jsonl`.
- `dispatch_setting_hint(setting)`: optional remediation text, such as another
  step field to use instead, which the host appends to its error for an
  unsupported setting. The default returns `None`.

The host gate, `check_dispatch_settings(integration, settings, *, via)`, cannot
be overridden by integrations. Steps run it before executable detection, with
*via* set to `"dispatch_command"` for command steps and `"build_exec_args"` for
prompt steps; the base `dispatch_command()` runs it with `"build_exec_args"`.
For each requested setting, in `DISPATCH_SETTINGS` order, the gate requires a
string of 1 to 64 letters, digits, `.`, `_`, or `-` that starts with a letter
or digit, support under the ownership rule above, and a receiving method that
accepts the keyword or `**kwargs`. It then calls `validate_dispatch_setting()`.
Each failure raises `DispatchSettingsError`, a `ValueError` whose `setting`
attribute names the setting, so the step can report where its value came from.
An unsupported-setting error lists the integrations that support the setting,
and an error about a malformed value reports only its type and length, never
the value. A translating method can also run the gate itself, with *via*
naming that method, so that direct calls are checked too.

The host cannot observe what the receiving method does with a declared
setting. An integration that declares support and then ignores the value, for
example by absorbing it in `**kwargs`, drops it silently: a declaration is a
promise to translate the setting.

## Output flavors

Choose the smallest base class that matches the agent's native format. The
format bases render shared `templates/commands/*.md`; `IntegrationBase.setup()`
copies templates raw unless overridden. Paths below are relative to each
agent's configured root.

| Flavor | Base class | Typical output | Arguments |
|---|---|---|---|
| Markdown commands | `MarkdownIntegration` | `commands/speckit.plan.md` | `$ARGUMENTS` |
| TOML commands | `TomlIntegration` | `commands/speckit.plan.toml` | `{{args}}` |
| YAML recipes | `YamlIntegration` | `recipes/speckit.plan.yaml` | `{{args}}` |
| Agent skills | `SkillsIntegration` | `skills/speckit-plan/SKILL.md` | `$ARGUMENTS` |
| Nonstandard or dual-mode | `IntegrationBase` or a targeted override of a format base | Agent-specific files, companions, or settings | Agent-specific |

`registrar_config["args"]` selects the installed argument syntax;
`command_filename()` and `setup()` are override points when the native layout
demands them. Keep mode selection, invocation spelling, and registration in
sync. Agent-specific layouts and options belong in the integration code and
the agent's [integration guide](../docs/integrations/index.md).

Core templates that call scripts declare `sh`, `ps`, and `py` commands in
`scripts:` frontmatter; template processing replaces `{SCRIPT}` with the
selected variant. `py` is opt-in; non-interactive init defaults to `sh` on
POSIX or `ps` on Windows. Maintain equivalent stdout behavior across all three.
All PowerShell scripts in the repository and all PowerShell functionality
generated from repository templates MUST support PowerShell 7 and later.
Preserve Bash and Python behavioral parity and follow the
[contributor testing guidance](../CONTRIBUTING.md#testing-deterministic-behavior)
for compatibility and validation requirements.
Bundled extension commands do not yet use this core-template script routing.
`__AGENT__` and command references are resolved during rendering, not by
adding per-agent wrapper scripts. For `generic`, extension registration
resolves the persisted `--commands-dir` rather than the static registry
placeholder; `--skills` emits skills into that same directory. Extension
commands with declared resources copy those files alongside their rendered
`SKILL.md` outputs, not into other command formats.

## External adapter package contract

A standalone ZIP, tar.gz, or tgz archive needs only these root files (a single
enclosing archive directory is also accepted):

```text
integration.yml
__init__.py
```

The descriptor is adapter metadata, not an inventory of Spec Kit commands:

```yaml
schema_version: "1.0"
integration:
  id: sample-agent
  name: Sample Agent
  version: "1.0.0"
  description: Adapter for Sample Agent
requires:
  speckit_version: ">=1.1.2.dev0"
```

`integration.author`, `repository`, and `license` are optional metadata.
When present in a descriptor or catalog entry, each must be a non-empty string.
Their types are validated before importing package code and on installed reload.
`requires.tools` is an optional list of mappings with a non-empty `name`,
optional boolean `required` (default `true`), and optional PEP 440 `version`
constraint. Installation and `specify check` probe required descriptor tools on
PATH. If a CLI adapter declares no required tools, `specify check` probes its
runtime executable rather than assuming its catalog ID is an executable.
Tool version detection is adapter-specific, not a generic invocation of arbitrary
`--version` commands. The Spec Kit constraint is parsed and enforced on install
and load, including development versions. Legacy `provides.commands` and
`provides.scripts` remain accepted and validated as optional metadata, but
are neither required nor used to install core commands.

The root module exports exactly one concrete `IntegrationBase` subclass with
`key == integration.id`. It can inherit a host format base and use relative
imports from helper modules in its own package:

```python
from specify_cli.integrations.base import SkillsIntegration


class SampleIntegration(SkillsIntegration):
    key = "sample-agent"
    config = {
        "name": "Sample Agent",
        "folder": ".sample-agent",
        "commands_subdir": "skills",
        "install_url": "https://example.com/sample-agent",
        "requires_cli": False,
    }
    registrar_config = {
        "dir": ".sample-agent/skills",
        "format": "markdown",
        "args": "$ARGUMENTS",
        "extension": "/SKILL.md",
    }
    multi_install_safe = True
```

`config.name` must match the descriptor. An optional class `version` must match
its version. Display names are rendered as literal text in discovery and lifecycle output;
brackets and Rich-like tags are valid name content, not console formatting.
`config` and `registrar_config` must provide the fields above; the registration
directory must match `folder/commands_subdir`. Output paths
must be canonical, project-local, and outside `.git` and `.specify`.
Registration extensions must be plain dotted filename suffixes (such as
`.md`) or, for Markdown skills, `/SKILL.md`; path traversal is not allowed.
The public class attribute `invoke_separator` must be a non-empty string;
`dev_no_symlink` and `multi_install_safe` must be booleans, including when
registrar configuration supplies its own optional values.
An explicit `registrar_config.invoke_separator` takes precedence over the class
default. `dev_no_symlink` is enabled when either the class or registrar
configuration enables it. Healthy registration and persisted recovery metadata
use the same resolved configuration.
An optional `registrar_config.legacy_dir` must be a non-empty canonical
project-relative directory under the same reserved-root and symlink restrictions;
home-relative destinations are not supported for external adapters.
A built-in integration whose skills live in the user's home directory declares
`registrar_config.home_scoped = True` (an optional boolean, default false). It
is the only signal extension lifecycle code uses to treat that integration's
resolved skills directory as a permitted home location, for example when
removing recorded skill resources; the engine does not infer home scope from
path strings. External adapters cannot set it.
An adapter's primary root and optional legacy destination must not overlap,
regardless of whether it supports multi-install. Multi-install-safe adapters
also cannot overlap another integration's agent roots or legacy destinations.
Comparisons use case-folded path components on every platform so
packages remain safe on case-insensitive filesystems. Custom
setup must keep generated agent files under its declared root, track writes
with `IntegrationManifest`, and leave shared infrastructure ownership to the
host. Use the host's format bases rather than copied core templates.

CLI adapters override `build_exec_args(prompt, *, model=None,
output_json=True, integration_args=None, integration_options=None,
project_root=None)` as appropriate. Every explicitly declared host keyword
parameter must have a default; accepting omitted keywords through `**kwargs`
is also supported. Validation checks both prompt-only and complete host calls.
This required signature does not change for
[per-step dispatch settings](#per-step-dispatch-settings), and installation
does not check dispatch-setting declarations. An adapter that does not declare
support never receives `reasoning_effort` or `context_size`: a step that
requests either fails before the adapter's CLI runs. Adapters opt in like
built-in integrations, and the host gate checks the declaration and the
receiving method's signature when a step requests a setting.
An adapter using only the host API and
standard library needs no pip installation or source-registry edit.
Import-side-effect registration is rejected.

Catalog entries require matching identity, name, version, and description,
plus `download_url`. Optional descriptor metadata and `requires`, when present
in the catalog, must match too. `sha256` is an optional 64-character hexadecimal
digest of the archive bytes; publishing a pinned URL and digest is recommended.
Downloads use the host authentication configuration, including authenticated
GitHub release assets. HTTPS is mandatory except for loopback HTTP development
servers. Redirects, archive format declarations, traversal, symlinks, and
bounded download/extraction limits are enforced.

### Storage, loading, and lifecycle

Trusted executable packages live in
`.specify/integrations/packages/<id>/`; their provenance, descriptor metadata,
and per-file hashes live in
`.specify/integrations/packages.json`. They are **not** generated agent files
and do not appear in `<id>.manifest.json`. The managed `.specify/.gitignore`
excludes both executable packages and their registry.
Authoritative execution consent lives in `~/.specify/integration-trust.json`,
never in project metadata. Projects containing that canonical trust path,
including a project rooted at `~/.specify`, cannot install or load adapters.
The trust path and local state are validated before importing a candidate.
Each grant binds the canonical project root,
integration ID, and the complete verified package file-hash mapping. Copying
a project, changing users, changing package bytes, or deleting a grant requires
a new local decision; a legacy project `trusted` field grants no authority.
Consent is checked before every load, including configuration-cache reuse.
The trust reader and writer share a 1 MiB byte limit. An update that would
exceed it fails before replacement, leaving the previous grants and recovery
records readable; existing grants are never evicted implicitly. The writer
persists the exact measured UTF-8 bytes, without platform newline translation.
Only recorded, locally trusted packages are loaded, and hash/descriptor
validation precedes import. Missing, modified,
incompatible, or unimportable implementations produce explicit errors.
Python source is verified again when imported, including relative helper
modules; cached bytecode is never used to execute package code.

Execution entry points load installed adapters before setup, agent configuration,
extension/preset registration, artifact resolution, status, and workflow dispatch. Fresh CLI
processes use the persisted package, not the catalog. Changing projects unloads
external registry entries, synthetic Python packages and their submodules, and
refreshes agent configuration/registrar caches in place. Built-in keys cannot
be replaced by packages.
Registry loading and configuration snapshots are synchronized. Each runtime
dispatch pins a context-local project registry and its verified Python namespaces
until dispatch finishes, including lazy relative imports. Switching another
thread to a different project cannot replace that dispatch's adapter, and
independent agent processes are not serialized by the registry lock.
Command and skill registration also pin the target project's registry for the
entire rendering operation, including implementation hooks and lazy relative
imports. A retained registrar or interleaved registration in another project
cannot substitute another project's adapter while rendering.
Catalog listing, catalog discovery, and `integration info` read metadata without
importing installed adapters. Merely checking that a directory is a Spec Kit
project does not load adapter code; registration managers load it when they
actually need the adapter's rendering configuration.
Workflow metadata inspection (`workflow status` and `workflow info`) also leaves
adapters unloaded, even if an installed package is damaged. Workflow run/resume
load adapters within their error-handling boundary and reload before dispatch.
Extension-native event refresh also loads and pins the project's trusted adapters,
including fresh-process event-only extension add/remove and enable/disable.
Adapter loading failures are reported as event-refresh failures, not skipped.

`init --integration`, `integration install`, and `integration switch` can
resolve an uninstalled adapter from an install-enabled catalog. `use` selects
an already installed adapter. `upgrade` downloads the catalog's current
version and requires a new trust decision; it still refuses modified generated
files unless `--force` is supplied. `uninstall` removes executable code and its
registration while retaining modified generated files unless forced.
Adapter lifecycle mutations are project-locked and journal operation-owned
file changes, including package code, metadata, shared infrastructure, and
generated artifacts. Initial inventories retain only names and filesystem
metadata; they do not copy agent trees, user data, or the installed package
store. Content snapshots are created lazily before the first observed mutation,
with an aggregate limit of 128 MiB of file content and 4,096 entries per
transaction. Exceeding either limit fails before the affected write or removal.
Preset and extension package installation/replacement, configuration rescue
directories, and project extension configuration participate in the journal.
Package replacements keep one bounded directory snapshot rather than duplicate
snapshots for every generated descendant. Replacement observations complete at
the actual copy/config-restore boundary, including failed copies, before command
registration or registry commit. Later observed descendant writes update that
directory's recorded identity without taking duplicate snapshots.
External init aborts its transaction when a requested preset or extension install
raises; built-in init without an external transaction retains its best-effort
optional-install behavior. Late external-init failures therefore
remove new packages and restore pre-existing package contents, not orphan sources
after their registries and agent outputs have been rolled back.
Failed setup or durable package commit restores those
changes, not entire agent directories or all of `.specify`. Independent workflow
progress and unowned user files are left untouched.
A built-in `upgrade`, or a built-in `init` into an existing directory, with no
external transaction journals the same way until its manifest and integration
state are saved, because `setup()` writes generated files, in place where they
exist, before the new manifest does. The upgrade journal starts before the first
shared-infrastructure refresh; the init journal starts at `setup()` and ends at
the `integration.json` write, so init's later shared-infrastructure install and
optional steps run after that commit, as before. Both journals' scopes are
`.specify` and the integration's own output. They take no project lock and read
no other integration's state; when the journal cannot cover the operation (a
symlinked or unsafe scope, an unreadable directory), it runs unjournalled as
before rather than failing. Extension and preset re-registration runs after that
commit, as best effort. A failed `init` into a new directory still removes the
directory instead.
Rollback also removes directories the operation created through
`make_directories()` and that are still empty, such as an output directory
`setup()` created before failing. It never removes a file that way, and it
leaves alone an empty directory that appeared from elsewhere during the
operation. A third-party `setup()` that calls `mkdir()` directly can leave an
empty directory behind after a failure.
While the lifecycle journal is active, install/switch failure handlers defer
cleanup to it rather than forcing teardown or rewriting fallback state first.
This preserves pending-file conflicts and the original directory inventory.
Rollback removes newly created empty parent directories only until the first
pre-existing parent;
original empty directories are preserved in project and built-in home scopes.
This includes empty Kimi legacy directories removed during migration or teardown;
non-empty legacy directories are not snapshotted merely for parent cleanup.
This also applies when an adapter records an already-written file.
Custom writes to existing files must use `IntegrationManifest.record_file()`
or the host's before-write primitives, such as
`IntegrationBase.write_file_and_record()`. `record_existing()` alone remains
supported for new files and unchanged existing files; it cannot recover bytes
already overwritten outside the journal. Such an unobserved overwrite fails
explicitly, retains the resulting file rather than deleting it, and reports
that its original bytes cannot be restored.
Concurrent edits to a managed file are preserved and reported with retained
recovery snapshots; a later host
write refuses to overwrite an edit made after its previous write. Extensions and presets
remain independently installed and follow the active integration as before.
If a write fails before its completion is observed, changed or newly present
bytes cannot be attributed to that operation. Rollback leaves those pending
paths untouched and retains recovery snapshots, including when a previously
existing path was deleted. An unchanged pending path needs no restoration.
Host settings merges, native event updates/removal, legacy migrations, and
extension/preset rendering caches participate in the journal without becoming
uninstall-owned files. Existing built-in home-scoped destinations are journaled
only for participating built-ins; external adapters remain project-local.
Host write helpers reject symlinked destinations and ancestors before creating
directories or writing. Manifest recording validates lexical paths before
resolution, including project-local and dangling symlinks, so resolution cannot
hide a link to an unrelated project file. Removing an owned leaf symlink unlinks
the link itself without following its target; declared output directories cannot
be symlinks. Manifest cleanup validates lexical ancestors before reading or
deleting a tracked file and immediately before unlinking it, even without an
active lifecycle journal. Unsafe paths are reported as preserved files rather
than followed through a symlink.
Cancelling initialization discards the prepared adapter without installing code
or reporting success. Stable lifecycle locks are user-local and keyed by
canonical project root, so cancellation does not create target lock scaffolding;
rollback removes a newly created target root only when it remains empty.
Local consent is atomic and user-local; a grant for an explicitly authorized
package may remain after failed setup, but cannot authorize different bytes or
a different project.
Metadata changed by another operation during preparation is not overwritten;
the operation exits with an explicit retry error.
External uninstall unregisters the adapter's owned extension/preset artifacts
before unloading its code, preserves user-modified contributions, and
re-registers contributions for a remaining default integration.
If filesystem recovery itself fails, the error reports retained snapshot
paths for manual recovery rather than deleting the only backup.
`upgrade --force` and `uninstall --force` can recover a recorded adapter whose
implementation is missing, modified, incompatible, or fails to import. Recovery
excludes only that adapter, validates the others, and uses validated manifest
ownership and registrar configuration saved in the user-local trust store for
cleanup. Recovery records bind the project and adapter to the previously trusted
package identity, verified registrar configuration, and generated paths.
New records retain the verified package file-hash mapping locally, so recovery
checks the package identity against its original project, key, and hashes,
not damaged bytes or edited project metadata. The identity must still have a
local trust grant; otherwise cleanup treats ownership proof as unavailable and
preserves generated files. Older hash-less ownership records remain supported
when their package identity has a local grant.
Ownership is replaced only after the durable package loads successfully, so a
failed upgrade cannot replace the previous adapter's recovery authority.
Generated-file manifests distinguish `whole`, `partial`, and `shared`
ownership. The event dispatcher is shared; merged native event settings are
partial. Trusted host event refreshes update only their touched ownership
claims in the user-local record, and active lifecycle transactions defer those
updates until their project writes commit. Editable project manifests cannot
add unrelated cleanup authority or promote shared settings to whole-file
ownership. Damaged fallback cleanup preserves shared and partial files,
including with `--force`; manual event cleanup may be needed. Older local
records without ownership modes conservatively preserve unproven files.
Edited project configuration or forged manifest ownership is rejected, as is
cleanup overlapping another integration's root. It reports this
recovery explicitly and never bypasses catalog source policy or the replacement
package's trust decision. Ordinary selection and lifecycle operations still fail
explicitly for damaged installed implementations.
After copying a project or changing users, review the adapter and run
`specify integration upgrade <id> --force --trust-integration` using an
install-enabled catalog to establish local consent. Forced uninstall can remove
an untrusted or missing package without importing it.
Forced recovery also accepts a recorded package leaf replaced by a regular file
or a symlink: it unlinks that owned leaf without following it, while rejecting
symlinked ancestors. Failed commits restore the original damaged leaf.
When local ownership proof is unavailable, including copied projects or older
grant-only trust stores, recovery preserves old generated files from cleanup and
warns that manual cleanup may be needed. A newly trusted replacement still
renders its declared destination under normal `upgrade --force` semantics;
old-only destinations are not deleted using unverified project metadata.

See the [catalog contract](../docs/integrations/catalog.md) and
[user reference](../docs/integrations/cli.md) for public commands.

## Ownership and lifecycle

An installation records its files and SHA-256 hashes in
`.specify/integrations/<key>.manifest.json`. Custom `setup()` code must track
files it creates via the manifest (`record_file()` or the base class's
write-and-record helpers). These APIs accept `ownership="whole"` (the default
for generated files), `"partial"`, or `"shared"` where applicable; recording
an existing file without a new mode retains its current mode. Do not claim
whole-file ownership merely because you merged settings into a user file:
partial and shared files are preserved by manifest-only uninstall.
`teardown()` preserves modified tracked files by default; `--force` can remove
them. Keep agent-specific settings and events consistent with that lifecycle.

`integration install`, `switch` and `upgrade` call
`preflight_setup(project_root, parsed_options, *, script_type)` before they
write shared templates, scripts or integration files. Override it to reject a
setup that would fail partway, raising `ValueError` or `OSError`; the CLI then
exits with the message and changes nothing. The default accepts every setup.

Event cleanup releases only the departing integration's dispatcher claim.
It deletes `.specify/events.py` only when that integration's current or prior
manifest records a produced copy and no other installed integration references
it. Unowned, partial, or merely recovered files are preserved, even with `--force`;
modified managed dispatchers are preserved with a warning unless forced.
An exact match with the current generated dispatcher (LF or CRLF) also permits
last-consumer cleanup when another integration regenerated the file and left
this integration's recorded hash stale. Matching generated content alone never
establishes ownership.
If the prior ownership manifest or non-forced dispatcher content cannot be
read, cleanup warns and preserves the dispatcher without blocking cleanup of
other integration-owned files.
Empty-event upgrades consult the prior manifest so the last managed dispatcher
is still cleaned up. Event helpers accept keyword-only `force=False`.
Teardown forwards `force` to `remove_events()` overrides that accept it
explicitly or via `**kwargs`; legacy `(project_root, manifest)` overrides
remain supported without that keyword. Signature compatibility is checked
before invocation, so errors raised inside an override are not retried.
Custom `setup()` implementations forwarding event emission should pass through
`opts["force"]` when present.

The integration does **not** own agent context files such as `AGENTS.md` or
`CLAUDE.md`. The opt-in `extensions/agent-context/` owns their defaults,
configuration, and managed sections; do not add `context_file` fields or
context-file handling to the CLI. `specify init` does not enable the extension
implicitly. Extensions and presets register command or skill overrides for the
current default integration, not every installed integration.

## Integration delivery boundary

Integration-specific behavior belongs in the integration package. Its delivery
PR may also include registry wiring, catalog metadata, integration-specific
tests, documentation, and agent-specific devcontainer tooling outside that
package. File location alone does not determine whether a separate PR is needed.

Every user-visible, agent-specific integration change MUST update
`docs/integrations/<key>.md` in the same change. Document behavior shared across
integrations in the [shared CLI reference](../docs/integrations/cli.md),
not in individual agent pages.

If delivery requires changes to shared runtime behavior, integration base
classes, rendering, lifecycle management, CLI behavior, or core templates or
scripts, it requires **at least two PRs**: a separate prerequisite PR for the
shared behavior and a PR for the integration itself. The shared change must
have independent justification and behavioral coverage, including regression
evidence for bug fixes, and must work and be testable without the new
integration. An agent-specific workaround is not sufficient justification for
changing core behavior.

The integration PR must identify its prerequisite PRs and must not merge until
they have merged. See the
[integration PR submission requirements](../CONTRIBUTING.md#integration-pull-requests).

## Adding an agent

1. Create the integration subpackage and class using the smallest matching
   format base. Define `config` and `registrar_config` for the agent's actual
   output layout.
2. Register the class alphabetically and add a matching entry to
   `integrations/catalog.json`.
3. Add focused coverage in `tests/integrations/test_integration_<package_dir>.py`
   for metadata, generated output, installation, and uninstall (including
   preservation of edited files where applicable).
4. Exercise `specify init my-project --integration <key>` and the install/uninstall
   lifecycle; update the [supported agents](../docs/integrations/index.md)
   and devcontainer setup if the agent needs additional tooling.

Prefer existing bases and shared processing over copied setup loops.


===== ARQUIVO: design/mcp.md =====
# Specify MCP Command Architecture

This document defines the architecture for exposing Specify operations through
the Model Context Protocol (MCP). It is the MCP counterpart to
[Specify CLI Command Architecture](cli.md).

Both adapters invoke the application layer defined by
[Shared Command Application Architecture](shared.md). This document owns MCP
tool identity, exposure, annotations, protocol mapping, and local stdio
hosting. It does not redefine semantic validation, orchestration, results,
warnings, errors, or side effects.

## Design goals

The MCP structure should make the answer to "where does this tool's behavior
live?" as predictable as the equivalent CLI question.

The design optimizes for:

- **One logical operation:** a CLI leaf and its MCP tool are two adapters for
  the same application behavior.
- **Adapter parity:** CLI and MCP inputs, results, warnings, errors, and side
  effects remain semantically equivalent.
- **Typed discovery:** each available MCP operation has a command-specific
  input and output schema.
- **Explicit exposure:** every CLI leaf has a reviewable MCP inventory
  disposition; tools are never exposed through filesystem discovery.
- **Small working context:** changing one operation should normally require
  only its domain, CLI adapter, MCP adapter, and mirrored tests.
- **Side-effect visibility:** project writes, execution, network access, trust
  decisions, and self-modification are declared for review and conservatively
  projected into standard MCP annotations.
- **Local stdio boundary:** protocol framing and diagnostics remain outside
  command behavior.

## Non-goals

This design does not:

- Make MCP a wrapper around the human CLI.
- Require every CLI leaf to be invokable regardless of risk or readiness.
- Turn existing human output into an MCP or JSON contract.
- Make `--json`, `--non-interactive`, or an MCP invocation imply `--force`,
  trust, destructive consent, or network permission.
- Define a public Python API for third-party callers. The supported external
  surfaces remain the CLI, MCP contracts, integrations, and workflow steps.
- Replace command-owned application behavior with one universal command
  engine or central service locator.
- Require an otherwise simple operation to be split into extra modules only
  for visual symmetry.

## Shared operation dependency

An MCP tool is a delivery adapter for a logical operation defined by
[the shared architecture](shared.md). It maps MCP input into the shared typed
request and maps the shared outcome into MCP structured content or a tool
error.

The MCP adapter owns:

- Tool name, description, annotations, and protocol schemas.
- Mapping between MCP content and shared request/outcome types.
- Per-group MCP registration and static inventory.
- Protocol diagnostics and local stdio server hosting.

It does not own semantic validation, application orchestration, side effects,
or command-specific domain contracts. It must not invoke Typer handlers, start
`specify` as application dispatch, scrape Rich output, or parse CLI stderr.

Shared MCP infrastructure may define protocol and registration primitives. It
must not become a central catalog of command-specific request models, results,
validation, or orchestration.

## Operation identity and MCP tool design

Each logical operation has three related identities:

| Surface | Example |
| --- | --- |
| Logical operation ID | `artifact.list` |
| CLI path | `specify artifact list` |
| MCP tool name | `specify_artifact_list` |

Operation IDs use dot-separated CLI path segments without the leading
`specify`. MCP tool names use the same segments with underscores and a
`specify_` prefix. Hyphens in CLI segments become underscores:

```text
specify extension set-priority
operation: extension.set-priority
tool: specify_extension_set_priority
```

An explicit override is allowed only to satisfy a protocol restriction or
resolve a demonstrated collision. The inventory must record the override and
the reason.

### First-class tools, not a generic execution facade

The MCP surface exposes each *eligible* CLI leaf as a first-class MCP tool.
A generic `specify_run_command` facade is not part of the architecture.

The MCP SDK creates one JSON input schema per registered tool from the tool's
typed callable. First-class tools therefore preserve:

- Per-command schemas and descriptions.
- MCP client discovery and argument validation.
- Command-specific output schemas and annotations.
- Reviewable registration and side-effect metadata.
- A direct mapping back to the CLI leaf and owning source files.

A generic facade would instead reduce the protocol-visible input to a command
string plus an opaque or oversized union of arguments. That weakens schema
validation, discoverability, side-effect review, and compatibility analysis.

Registration is organized per command hierarchy so command-specific contracts
remain reviewable without being hidden behind a generic tool.

### Command inventory

The CLI leaf inventory at the time this design was established is:

```text
root: init, check, version, mcp
self: check, upgrade
extension: add, disable, enable, info, list, remove, search, set-priority,
  update
extension.catalog: add, list, remove
integration: install, uninstall, switch, upgrade, list, status, use, search,
  info, scaffold
integration.catalog: add, list, remove
event: run
preset: list, add, remove, update, search, resolve, info, set-priority, enable,
  disable
preset.catalog: add, list, remove
artifact: list, info, lookup
bundle: search, info, list, install, add, update, remove, validate, build, init
bundle.catalog: add, list, remove
workflow: run, resume, status, list, add, remove, update, enable, disable,
  search, info, resolve
workflow.catalog: add, list, remove
workflow.step: list, add, remove, search, info
workflow.step.catalog: add, list, remove
workflow.overlay: add, set-priority, enable, disable, remove, list
```

`mcp` is excluded because it starts the local stdio server. Every other
available leaf maps to a first-class tool using the naming rule above. A leaf
that is unavailable or excluded must still have an explicit hierarchy-owned
inventory record and reason.

This list documents the command namespaces; it is not a registration source.
The hierarchy-owned inventory and its parity tests are authoritative.

Metadata-only inventory or describe tools may exist for diagnostics. They do
not replace first-class operation tools. A generic execution tool is not part
of this architecture.

## Naming and file layout

MCP adapters mirror the CLI command path and live beside the owning command
and domain code:

```text
src/specify_cli/extensions/
├── __init__.py
├── _commands.py
├── _mcp.py
├── command_add.py
├── mcp_add.py
├── command_list.py
├── mcp_list.py
└── catalog/
    ├── __init__.py
    ├── _mcp.py
    ├── command_add.py
    ├── mcp_add.py
    ├── command_list.py
    └── mcp_list.py
```

The conventions are:

- `command_<name>.py` is the sole CLI adapter for a real leaf command.
- `mcp_<name>.py` is the sole MCP adapter for the same logical operation.
- `_mcp.py` owns explicit MCP registration and inventory for a command group.
- Nested directories continue to correspond to real CLI namespaces or bounded
  subdomains, following [the CLI design](cli.md#nested-command-groups).
- Shared operation and phase modules follow
  [the shared naming rules](shared.md#naming-and-layout).
- Tests mirror these names under `tests/specify_cli/`.

Do not create a top-level MCP mirror of the entire CLI tree under
`mcp_server/commands/`. That would separate command contracts from their
owning domains and make unrelated command hierarchies depend on a central
package.

Do not add `_mcp.py` merely for symmetry. A package with one small tool may
register it through an existing focused registration module. Create `_mcp.py`
when the hierarchy needs an explicit list of several tools, shared adapter
helpers, or inventory dispositions.

## Registration and explicit inventory

Registration remains explicit at each command-group boundary.

For a group such as `artifact`:

1. `artifacts/_mcp.py` lists every `artifact.*` CLI leaf.
2. Each leaf has exactly one inventory record.
3. Available records import and register their `mcp_<name>.py` adapter.
4. Unavailable and excluded records state a reason.
5. The root MCP composition module calls `artifacts._mcp.register(...)`.

The root MCP server may aggregate hierarchy registration functions, but it
must not own their command-specific schemas or dispatch behavior. Registration
imports are explicit and consistently ordered. Filesystem scanning,
`command_*.py` introspection, and decorator side effects are not substitutes
for an inventory.

A conceptual inventory record contains:

```text
operation_id
cli_path
mcp_tool_name
contract_version
disposition
disposition_reason
capabilities
network_access
```

The static disposition values are:

- `available`: implemented and registered as a first-class tool.
- `unavailable`: the logical operation is known but cannot be offered in the
  current distribution or platform; the record states the concrete reason.
- `excluded`: the command is intentionally not an MCP operation.

Every CLI leaf must appear exactly once. The inventory parity test fails for a
missing leaf, duplicate logical operation, duplicate tool name, stale CLI
path, or unexplained exclusion.

### Permanent and conditional exclusions

`specify mcp` is permanently excluded because it starts the local stdio server;
an MCP tool that starts another MCP server would be recursive infrastructure,
not an application operation.

Other commands are not excluded merely because they mutate state. Their
side effects are declared so MCP hosts and clients can make informed exposure
and confirmation decisions. For example:

- `self.upgrade` has static disposition `available` when its first-class tool
  is implemented and declares local reads, execution, and self-modification.
- `event.run`, `workflow.run`, and `workflow.resume` are execution operations
  that may also persist project state.
- `init`, add/remove/update commands, and configuration changes are
  project-write operations, with execution and other independent
  capabilities declared when their paths require them.
- `check` launches installed host tools to inspect their versions, so it
  requires execution capability even though it does not persist changes.
- A command that still depends on prompts, writes directly through its Typer
  handler, or lacks a typed result must not be marked `available`.

Unavailability and exclusion are reviewable architecture decisions, not silent
omissions.

## MCP contract projection

Shared request, outcome, warning, error, validation, and contract-version rules
are defined by
[Shared Command Application Architecture](shared.md#typed-request-contract).
The MCP adapter projects that contract onto MCP:

- Its input schema is command-specific and maps into the shared typed request.
- It performs protocol/schema validation but no state-dependent semantic work.
- It projects the operation's side-effect and network metadata into standard
  MCP annotations while the hierarchy-owned inventory retains the exact
  declarations.
- It maps the shared result and warnings into command-specific structured
  content.
- It maps expected shared errors into MCP tool errors without adding
  success-shaped fallbacks.

MCP protocol envelopes do not force a universal application result envelope.
The command/domain hierarchy continues to own the semantic result shape.
The hierarchy-owned inventory records `contract_version` for compatibility and
parity tests, but the local MCP protocol does not add a custom version field to
tools or results.
Unexpected exceptions become sanitized `internal_error` tool failures and are
logged only through the MCP diagnostic channel.

## Project directory and execution environment

Project-scoped MCP tools accept an optional project directory when their use
case needs one. If omitted, project discovery starts from the server launch
working directory, matching normal CLI behavior. The adapter maps that explicit
path into the shared request. The shared operation resolves it through the same
domain helper used by CLI and produces the same semantic errors.

The adapter and shared operation follow these rules:

- Do not call `os.chdir()` for an MCP request. A long-lived server may process
  concurrent or sequential calls with different project contexts.
- Pass the resolved project or target path explicitly through operation phases.
- Use the same shared Python/domain helpers as CLI for distribution metadata,
  bundled assets, project files, and other application behavior.
- Do not infer the project from an unrelated server process state after the
  invocation begins.

`init` is a special project-creation operation: its request identifies the
target directory rather than an existing project root.

Local stdio runs with the operating-system permissions of the server process,
just as the CLI runs with its process user's permissions. The command
architecture does not claim to provide a per-operation filesystem sandbox. A
host that needs confinement runs the MCP server inside an OS sandbox, container,
or restricted account.

## Non-interactive behavior

MCP operations are always non-interactive:

- They never read stdin.
- They never open arrow-key selectors or terminal confirmations.
- They never wait for an answer that is not represented in the request.
- A safe documented default may be applied only when the CLI operation uses
  the same non-interactive default.
- If no safe default exists, return a structured `input_required` or
  `confirmation_required` error explaining which field must be supplied.

Machine mode is not consent. Starting MCP, using `--json` or
`--non-interactive`, or receiving a host confirmation does not imply:

- `force=true`.
- Trust of an external URL or downloaded executable content.
- Permission to overwrite user-modified files.
- Permission to execute behavior that the caller did not explicitly request.

The caller must explicitly invoke an execution operation, supply any
command-specific consent fields, and satisfy the shared operation's semantic
validation. MCP annotations and host UI are advisory; they do not substitute
for required request values.

## Capability and network metadata

Operations declare capabilities according to
[the shared capability contract](shared.md#capability-declarations). These are
cumulative descriptions, not a highest-risk hierarchy. Examples:

```text
version       -> {local-read}
check         -> {local-read, execution}
workflow.run  -> {local-read, project-write, execution}
self.upgrade  -> {local-read, execution, self-modifying}
```

`read-only` is a derived description, not a declared capability. A
request is read-only only when it requires no `project-write`, `execution`, or
`self-modifying` capability. An operation that launches a binary is therefore
not read-only even if it does not persist changes.

Network access is an independent declaration: `none`, `optional`, or
`required`. A read-only search may use the network, while a project-write
operation may be fully offline.

The hierarchy-owned inventory retains the exact capability set and network
state for review and parity tests. Standard MCP `ToolAnnotations` are hints,
not a lossless capability contract:

- `readOnlyHint` is true only when the operation has no `project-write`,
  `execution`, or `self-modifying` capability.
- `destructiveHint` is omitted when `readOnlyHint` is true. Otherwise it is
  true when the operation may overwrite, delete, replace, or reconfigure
  existing state, and false only for additive updates.
- `idempotentHint` is true only when the operation contract guarantees that
  repeated calls with the same arguments have no additional effect.
- `openWorldHint` is true when network access is `optional` or `required`, or
  when execution may interact with external entities not bounded to the
  process, installation, or selected project.

The latter three hints depend on the full operation contract and are not
derived from the capability set alone. Exact capability names and the
three-state network declaration remain architecture and inventory metadata,
not protocol fields. This architecture does not require a custom `_meta`
contract or inventory tool.

The stdio server does not implement an allow/deny policy engine or
request-specific availability state. An MCP host or client may use standard
annotations to inform visibility or confirmation, but the hints are not an
access-control boundary.

The server still enforces semantic request requirements such as `force`,
external-source trust, and command-specific confirmation fields because those
belong to the shared operation contract.

`execution` declares that an operation may launch a child process. That child
runs with the MCP server process user's privileges unless the host externally
sandboxes the server. Setting cwd inside a project is not a security boundary,
and this command architecture does not claim otherwise.

## Trust, confirmation, and network responsibilities

The shared operation owns the semantic rule that an action requires trust or
confirmation. The adapters own how explicit consent enters the request.

- External URL installation remains default-deny without an explicit trust
  field.
- A non-empty target directory remains protected without explicit overwrite
  consent.
- Catalog discovery permission does not imply install permission.
- Network availability does not imply trust in arbitrary returned content.
- Redirect, digest, source, and compatibility validation remain domain
  behavior, shared by both adapters.
- Transport authentication does not replace semantic consent.

Network calls use bounded connect/read timeouts. Operations do not silently
switch from offline to online behavior. When a request supports offline
behavior, the input states it explicitly or uses the same documented default
as the CLI.

## Timeouts, stdin, and bounded output

The stdio adapter owns response-size enforcement.

- Subprocesses and network calls receive explicit server-side timeouts.
- A complex operation may define an operation-owned timeout; there is no
  universal invocation context.
- Transactional mutations roll back or report partial state according to
  their domain contract.
- A server-enforced timeout while the request remains active returns a
  structured timeout error, never a successful empty result.
- No operation reads stdin or inherits an interactive child stdin.
- Captured stdout/stderr and diagnostic details are size-bounded.
- Potentially large lists use command-owned limits or pagination.
- Truncation is explicit and includes a continuation cursor or a clear
  `truncated` marker; it is never silent.
- MCP response-size enforcement belongs to the adapter; pagination semantics
  belong to the command hierarchy.

## Local stdio server boundary

`specify_cli/mcp_server/` owns server composition and stdio protocol hosting,
not command behavior.

The MCP server runs locally over stdio because its operations act on the local
project, Specify installation, filesystem, and host tools:

- Stdout is reserved for MCP protocol frames.
- Logs and diagnostics use stderr or the SDK's logging channel.
- Startup banners, Rich rendering, and CLI warnings never enter stdout.
- The server uses the launch process user's local permissions.

An illustrative infrastructure layout is:

```text
src/specify_cli/mcp_server/
├── __init__.py
├── server.py
├── registry.py
└── stdio.py
```

Create only the modules justified by implemented behavior. The layout defines
an architectural boundary, not a requirement to add empty files.

## Testing structure

Shared operation, CLI adapter, and parity coverage follows
[the shared testing structure](shared.md#testing-structure) and
[the CLI test structure](cli.md#test-structure). MCP adds the following layers.

### MCP adapter tests

- Verify tool name, description, annotations, and exact input/output schemas.
- Verify mapping to the shared operation request and outcome.
- Verify structured warnings and tool errors.
- Verify trust failures, server-enforced timeout errors, and output-budget
  failures.
- Verify project-directory mapping and operation dispatch without `os.chdir()`.
- Verify standard tool annotations follow the conservative mapping and the
  inventory retains exact capability and network declarations.

### Inventory tests

- Walk the actual CLI command tree and require one MCP inventory disposition
  for every leaf.
- Reject duplicate operation IDs and MCP tool names.
- Require reasons for every unavailable or excluded command.
- Verify available tools are registered by the owning hierarchy.
- Verify inventory capability and network metadata match the shared operation
  descriptors.
- Preserve total pytest collection when tests move, as required by the CLI
  architecture.

### Protocol tests

- Keep an in-memory MCP registration and dispatch test.
- Keep a real stdio initialize/list/call test with protocol-pure stdout.
- Test malformed input, unavailable tools, internal failure sanitization, and
  output bounds as negative cases.

Behavioral changes follow
[Testing deterministic behavior](../CONTRIBUTING.md#testing-deterministic-behavior):
positive and negative evidence is required, and bug fixes need before-and-after
regression evidence.

## Representative operation layouts

### `version`: simple, process-scoped read

```text
src/specify_cli/
├── _operation_version.py
├── command_version.py
└── mcp_version.py

tests/specify_cli/
├── test_operation_version.py
├── test_command_version.py
└── test_mcp_version.py
```

Contract:

```text
operation_id: version
cli_path: specify version
mcp_tool_name: specify_version
capabilities: [local-read]
network_access: none
```

`_operation_version.py` owns typed version collection and `VersionResult`,
using the normal shared version/domain helper. `command_version.py` renders the
panel, feature text, or established JSON object. `mcp_version.py` returns the
same result fields as structured content. No adapter starts a child process.

### `artifact list`: project-scoped read

```text
src/specify_cli/artifacts/
├── __init__.py
├── _commands.py
├── _mcp.py
├── _operation_list.py
├── command_list.py
└── mcp_list.py

tests/specify_cli/artifacts/
├── test_operation_list.py
├── test_command_list.py
└── test_mcp_list.py
```

Contract:

```text
operation_id: artifact.list
cli_path: specify artifact list
mcp_tool_name: specify_artifact_list
capabilities: [local-read]
network_access: none
```

The request contains an optional project directory. The shared operation
resolves and validates that path, uses `ArtifactCatalog`, and returns typed
artifact rows. The CLI adapter preserves its JSON stream contract; the MCP
adapter exposes the rows through its output schema and never captures CLI
stdout. Large results use explicit operation limits or pagination rather than
silent truncation.

### `init`: complex project mutation

```text
src/specify_cli/
├── command_init.py
├── mcp_init.py
├── _operation_init.py
├── _operation_init_validation.py
├── _operation_init_plan.py
├── _operation_init_apply.py
└── _operation_init_finalize.py

tests/specify_cli/
├── test_command_init.py
├── test_mcp_init.py
├── test_operation_init.py
├── test_operation_init_validation.py
├── test_operation_init_plan.py
├── test_operation_init_apply.py
└── test_operation_init_finalize.py
```

This remains at the root; an `init/` directory would incorrectly imply a
`specify init ...` nested command group.

Contract:

```text
operation_id: init
cli_path: specify init
mcp_tool_name: specify_init
capabilities: [local-read, project-write, execution]
network_access: optional
```

The request explicitly carries the target, integration, script type, optional
preset/extensions, `force`, and external-URL trust decision. The MCP adapter
never prompts and never turns its machine context into force or trust. The
shared operation validates inputs, builds a plan, applies transactional
changes, and returns created/updated paths plus structured warnings. The CLI
adapter may gather interactive choices before constructing the same request.
Bundled templates and scripts use the same shared asset helpers as CLI.

If the target is non-empty and `force` is false, both adapters receive the same
semantic confirmation-required failure. The CLI may respond by prompting and
retrying with explicit consent; the MCP tool returns the structured error and
requires a new call with `force=true`.

## Anti-patterns

Avoid:

- MCP calling Typer handlers directly.
- MCP starting the human CLI for normal dispatch.
- Parsing Rich output, terminal text, or CLI stderr to recover results.
- Duplicating command orchestration in an MCP adapter.
- Defining command-specific request and result models in a central MCP
  catalog.
- Hiding behavior behind a central service locator or string-based dispatcher.
- Exposing every operation through one generic run tool.
- Forcing every command into an oversized universal execution engine.
- Treating MCP tool annotations or host confirmation as semantic `force`,
  trust, or destructive consent.
- Treating machine mode as force, trust, overwrite consent, or execution
  permission.
- Reading stdin or changing process-wide cwd during a tool call.
- Auto-registering tools by scanning files or importing every
  `command_*.py`.
- Creating an MCP directory tree that duplicates and detaches the CLI/domain
  hierarchy.
- Adding operation phases or `_mcp.py` files solely for symmetry.
- Silently omitting CLI leaves from the MCP inventory.
- Returning partial, truncated, or fallback data as a successful complete
  result.
- Letting stdio protocol concerns leak into command contracts.

## Review checklist

For a new or migrated MCP operation:

- [ ] The CLI leaf and MCP tool map to one logical operation ID.
- [ ] Both adapters dispatch into the same typed shared implementation.
- [ ] The MCP tool is first-class and has a command-specific schema.
- [ ] The tool name and source layout mirror the CLI path.
- [ ] The owning command hierarchy declares registration and inventory.
- [ ] Availability, capabilities, network access, and inventory contract
      version are explicit.
- [ ] Non-interactive behavior does not imply force, trust, or consent.
- [ ] Project paths are normalized and passed explicitly without `os.chdir()`.
- [ ] Timeouts, stdin, and output bounds are handled.
- [ ] Existing CLI human and JSON behavior remains compatible.
- [ ] Operation, CLI adapter, MCP adapter, parity, and protocol tests cover
      positive and negative behavior.
- [ ] Stdio remains protocol-pure, and command behavior stays outside server
      hosting.
- [ ] No command behavior was added to central MCP infrastructure.


===== ARQUIVO: design/shared.md =====
# Shared Command Application Architecture

This document defines the application layer beneath Specify delivery adapters.
A logical operation has one shared implementation. The CLI, MCP, and any future
delivery surface translate their inputs into that operation and translate its
outcome into their own output and error conventions.

[Specify CLI Command Architecture](cli.md) defines the Typer/terminal adapter.
[Specify MCP Command Architecture](mcp.md) defines MCP tool exposure, protocol
mapping, and transport. Neither adapter document owns application behavior.
[Remote Catalog Contracts](catalogs.md) records the behavior-preserving
boundaries for catalog-backed domain services.

## Design goals

The shared layer optimizes for:

- **One behavior:** every adapter for a logical operation invokes the same
  semantic implementation.
- **Adapter independence:** adapters own invocation and reporting without
  calling or parsing one another.
- **Typed contracts:** requests, results, warnings, and expected errors are
  explicit and testable.
- **Lean boundaries:** shared code contains application behavior, not a
  universal runtime, service locator, transport abstraction, or policy engine.
- **Explicit paths:** project and target paths are passed as operation inputs
  rather than established through mutable process cwd.
- **Reviewable ownership:** application behavior has a predictable source and
  mirrored tests.

## Non-goals

The shared layer does not:

- Standardize how adapters spell arguments, display progress, or format human
  output.
- Require byte-identical CLI JSON and MCP protocol envelopes.
- Turn operations into a universal string-based command dispatcher.
- Replace focused domain modules with a central execution engine.
- Define CLI prompting, MCP host approval, transport authentication, or host
  sandboxing.
- Require a context object or extra module when ordinary typed parameters and
  an existing domain module are sufficient.

## One logical operation, multiple adapters

Adapters are peers above one application operation:

```text
CLI arguments/options ─┐
MCP tool input JSON ───┼─> typed request -> shared operation -> typed outcome
future adapter input ──┘

typed outcome ─────────┬─> CLI text, JSON, warnings, and exit status
                      ├─> MCP structured content or tool error
                      └─> future adapter representation
```

The shared operation is the semantic source of truth. Equivalent requests
produce equivalent results, warnings, expected failures, and side effects.

An adapter must not:

- Invoke another adapter.
- Parse another adapter's output.
- Reimplement semantic validation or application orchestration.
- Add semantic defaults, trust, consent, or side effects absent from the
  shared request.

## Ownership boundaries

| Concern | Owner |
| --- | --- |
| Logical operation ID and contract version | Relevant command/domain hierarchy |
| Typed request, result, warning, and error models | Relevant command/domain hierarchy |
| Semantic validation, orchestration, and side effects | Shared operation and domain modules |
| Operation-private phases | `_operation_<name>_<phase>.py` |
| Project and target path validation | Shared operation or focused domain helper |
| Bundled assets and distribution metadata | Existing shared/domain resource helpers |
| CLI syntax, prompting, rendering, JSON, and exit codes | CLI adapter |
| MCP schemas, annotations, protocol mapping, and tool errors | MCP adapter |
| MCP server lifecycle and transport | MCP infrastructure |

Domain behavior that already has a focused Typer-free owner remains there. A
dedicated `_operation_<name>.py` coordinates domain calls only when an adapter
would otherwise own semantic validation or orchestration.

## Logical operation identity

The operation ID follows the CLI leaf path without the leading `specify`:

```text
specify version                -> version
specify artifact list          -> artifact.list
specify extension set-priority -> extension.set-priority
```

The ID names application behavior, not a transport endpoint. Adapter identities
derive from it:

```text
operation: artifact.list
CLI:       specify artifact list
MCP:       specify_artifact_list
```

An operation descriptor declares the metadata shared by adapters:

```text
operation_id
contract_version
request_type
result_type
warning_types
error_types
capabilities
network_access
```

Adapter registration extends this metadata without moving command-specific
contracts into central infrastructure.

## Naming and layout

Use an existing focused domain module when it already provides the correct
Typer-free application entry point. Otherwise use:

```text
_operation_<name>.py
```

For example:

```text
src/specify_cli/
├── _operation_version.py
├── command_version.py
└── mcp_version.py
```

A simple operation stays in one operation or domain module. Do not split it for
symmetry.

When a complex operation has cohesive phases with distinct invariants, failure
behavior, rollback, or tests, use:

```text
_operation_<name>.py
_operation_<name>_<phase>.py
```

For example:

```text
src/specify_cli/
├── _operation_init.py
├── _operation_init_validation.py
├── _operation_init_plan.py
├── _operation_init_apply.py
├── _operation_init_finalize.py
├── command_init.py
└── mcp_init.py
```

`_operation_init.py` is the shared application entry point. Phase modules do
not register commands or tools.

Adapter-only phases retain adapter-specific names:

```text
_command_<name>_<phase>.py
_mcp_<name>_<phase>.py
```

If more than one adapter needs a phase, it belongs in the shared operation or
domain layer.

Nested directories continue to represent real command namespaces or bounded
subdomains. Do not create an operation-phase directory that implies a
nonexistent CLI namespace.

## Typed request contract

The relevant command/domain hierarchy owns a typed request model. It:

- Uses semantic names rather than CLI flag or MCP field implementation names.
- Distinguishes omitted values from explicit false, empty, or null values.
- Rejects unknown fields.
- Represents paths, enums, identifiers, and bounded collections explicitly.
- Carries explicit consent such as `force` or external-source trust only when
  the operation defines that behavior.

Adapters parse their transport input and map it into this request. Semantic
validation remains in the shared operation.

## Invocation lifecycle

Invocation follows a small, explicit sequence:

1. The adapter parses and schema-validates its input.
2. The shared operation performs pure request validation.
3. The shared operation performs state-dependent validation, orchestration, and
   side effects.
4. The operation returns its typed outcome for adapter-specific reporting.

The CLI normally proceeds under the invoking user's operating-system
permissions. MCP publishes operation metadata so its host or client can decide
whether to expose, confirm, or invoke a tool. Once invoked, both adapters call
the same application implementation.

## Project and working-directory handling

Project-scoped request types carry an explicit project directory, or an
explicit value derived by the adapter from its launch working directory:

- CLI defaults to the cwd captured when the command invocation begins.
- Local stdio MCP defaults to the cwd captured when the server starts.
- A caller may supply a project or target directory when the command supports
  it.

The shared operation or focused domain helper resolves and validates the path,
including `.specify` project checks where required. It passes the resolved path
through domain calls and operation phases.

Shared code must not call `os.chdir()` to establish request state. A long-lived
MCP server may handle calls for different projects, and process-wide cwd would
couple otherwise independent invocations.

Package metadata and first-party bundled assets use normal shared Python/domain
helpers such as `importlib.metadata`, `importlib.resources`, or the established
asset resolver. They are not caller-selected project paths and require no
universal application-resource abstraction.

This architecture does not claim that an in-process path check is an operating
system sandbox. CLI and local stdio MCP run with the permissions of their
process user. A deployment that requires filesystem confinement must sandbox
the MCP server process; command behavior does not implement a second virtual
filesystem.

## Typed outcome contract

The operation returns a typed outcome containing:

- The command-specific result.
- Zero or more structured warnings.
- Command-relevant execution metadata such as changed paths or transaction
  status.

Warnings have a stable code, human-readable message, and typed details. The
operation does not print them. Each adapter decides how its surface represents
them.

There is no mandatory universal success envelope. Command-specific output
types remain owned by the command/domain hierarchy.

## Structured errors

Expected failures use a transport-neutral operation error:

```text
code
message
details
retryable
```

The operation hierarchy owns error codes and detail schemas. Adapters map them:

- CLI maps them to human or JSON failure output and established exit codes.
- MCP maps them to structured tool errors.

Shared errors contain no CLI exit code, Rich markup, MCP content block,
traceback, raw subprocess output, or secret.

Unexpected exceptions are normalized by the adapter boundary to a sanitized
internal error and logged only through the adapter's diagnostic channel.

## Contract versions and machine compatibility

The operation descriptor is the source of truth for `contract_version`. The
version covers the semantic request, result, warning, and expected-error
contract, not package or transport versions.

Both adapters conform to that declared version. It is hierarchy-owned source
and inventory metadata used by adapter contract tests; it is not automatically
injected into CLI JSON or MCP tool metadata. A version field appears in a
machine result only when that command's established result contract defines
one.

Contract evolution follows these rules:

- Backward-compatible optional fields and warning codes may retain the current
  major version.
- Removing, renaming, or changing the meaning of an input, output, warning, or
  error requires a new major version and explicit compatibility strategy.
- Adapter-only presentation changes do not change the operation contract
  version.
- Tests lock established adapter schemas and machine-output shapes to the
  declared contract.

## Capability declarations

Capabilities are cumulative operation metadata:

| Capability | Meaning |
| --- | --- |
| `local-read` | Reads local process, installation, host, or project state |
| `project-write` | Creates or changes project or target files/configuration |
| `execution` | Starts host tools, workflows, hooks, agents, or processes |
| `self-modifying` | Changes the Specify installation or machine-level state |

The descriptor declares the conservative union an operation may require.
Adapters and hosts use this metadata for discovery, review, and confirmation;
it does not add a policy engine to the shared layer.

`execution` means the operation may start a child process with the MCP server
process user's privileges. It is not a filesystem sandbox. A host that needs
stronger isolation runs the server inside an appropriate OS sandbox, container,
or restricted account.

Network access is declared separately as `none`, `optional`, or `required`.
Trust and destructive consent remain explicit request values, not implied
capabilities.

## Trust and consent

The shared operation owns semantic rules that require explicit request values:

- Trusting an external URL or downloaded executable content.
- Overwriting a non-empty target or user-modified file.
- Selecting a workflow, hook, installer, or other executable operation and
  supplying any confirmation fields that operation defines.
- Performing a self-modifying action.

The CLI may prompt before constructing or retrying a request. MCP never prompts
and returns a structured input- or confirmation-required error when the
request lacks required consent.

Machine-readable mode, non-interactive mode, transport authentication, or a
host confirmation never implies `force`, trust, or destructive consent.

## Timeouts and bounded output

Do not force every operation through a universal runtime object.

- The stdio adapter enforces response-size limits.
- Subprocess and network helpers receive explicit timeouts from the operation
  that invokes them.
- Potentially large commands own pagination or limit fields in their request
  and result contracts.
- Truncation is explicit and never returned as a successful complete result.

CLI and MCP adapters may choose different presentation limits, but neither may
change the semantic result silently.

## Testing structure

Tests mirror source ownership:

```text
src/specify_cli/artifacts/_operation_list.py
tests/specify_cli/artifacts/test_operation_list.py

src/specify_cli/artifacts/command_list.py
tests/specify_cli/artifacts/test_command_list.py

src/specify_cli/artifacts/mcp_list.py
tests/specify_cli/artifacts/test_mcp_list.py
```

Operation tests cover:

- Valid requests and intended results.
- Pure and state-dependent validation failures.
- Warnings and structured errors.
- Side effects, rollback, trust, consent, network behavior, and execution.
- Explicit project/target paths without process-wide cwd changes.
- Domain behavior without Typer, Rich, MCP, or transport assertions.

Adapter tests cover invocation mapping, metadata, and adapter-specific
reporting.

Parity tests invoke CLI and MCP adapters against the same operation fixture and
compare semantic request, result, warning, error, and side-effect behavior.
Parity does not require byte-identical presentation.

Behavioral changes follow
[Testing deterministic behavior](../CONTRIBUTING.md#testing-deterministic-behavior):
positive and negative evidence is required, and bug fixes need before-and-after
regression evidence.

## Anti-patterns

Avoid:

- Calling a Typer handler from MCP or an MCP tool from CLI.
- Invoking the human CLI as application dispatch.
- Parsing Rich, stdout, stderr, or protocol output to recover domain results.
- Duplicating validation or orchestration in adapters.
- Adding adapter concepts to request, outcome, warning, or error models.
- Hiding operations behind a central string dispatcher or service locator.
- Adding a universal invocation context, filesystem abstraction, or resource
  provider when focused Python parameters and existing helpers suffice.
- Letting adapters infer force, trust, consent, or extra capabilities.
- Reading mutable process cwd instead of passing an explicit path.
- Splitting simple operations or creating phase modules solely for symmetry.

## Review checklist

For an operation with CLI and MCP adapters:

- [ ] One logical operation ID identifies both surfaces.
- [ ] Both adapters map into the same typed request and shared entry point.
- [ ] Semantic validation, orchestration, and side effects are below adapters.
- [ ] Adapter modules contain only invocation, mapping, presentation, and
      adapter-specific concerns.
- [ ] Shared request, outcome, warning, and error types are transport-neutral.
- [ ] Project and target paths are explicit; shared code does not call
      `os.chdir()`.
- [ ] MCP annotations and inventory reflect operation metadata without moving
      host approval behavior into the shared layer.
- [ ] CLI exit codes and MCP tool errors remain adapter-owned.
- [ ] Contract-version ownership and compatibility tests are explicit.
- [ ] Operation tests and adapter parity tests cover positive and negative
      behavior.
- [ ] No adapter invokes or parses another adapter.


===== ARQUIVO: design/workflow-step.md =====
# Workflow Step Design

A workflow step type defines what a `type:` in workflow YAML does. This is an
extension point of the workflow engine, distinct from an agent integration:
integrations dispatch work to an agent; steps validate and execute workflow
behavior. For the overall engine, see
[Workflow API and execution model](https://github.github.io/spec-kit/workflows/api.html); for YAML usage,
see [Workflows](https://github.github.io/spec-kit/workflows/overview.html).

## Delivery and registration

| Route | Source | Registration |
|---|---|---|
| Built-in | `src/specify_cli/workflows/step/<package>/__init__.py` | Explicit import and `_register_step()` in `src/specify_cli/workflows/__init__.py` |
| Installed | Package under `.specify/workflows/steps/<id>/`, containing `step.yml` and `__init__.py` | `load_custom_steps(project_root)` loads a matching `StepBase` subclass at workflow run/resume |

`STEP_REGISTRY` maps each `type_key` to a single step instance. Built-in keys
are snapshotted in `BUILTIN_STEP_TYPES` before project steps are loaded; do not
infer built-in status from the mutable registry. Installed packages can be
found through step catalogs and added with `specify workflow step add <id>`.
The default community catalog is discovery-only, not an install or trust
endorsement. Review external step code before installing it: loading a package
imports and executes its Python module.

## Step contract

Subclass `StepBase` from `src/specify_cli/workflows/base.py`, set `type_key`
to the workflow YAML `type`, and implement
`execute(config: dict[str, Any], context: StepContext) -> StepResult`.
Override `validate(config)` for step-specific errors; the base validator
requires an `id`. Omitting `type` in YAML selects the built-in `command` step.

`StepContext` supplies inputs, previous step results, workflow defaults, run
and project paths, and iteration/resume context. Return a `StepResult` with a
`StepStatus`, an output mapping, and an error message on failure. The engine
records the result for later `{{ steps.<id>.output.* }}` expressions and
persists run state. `PAUSED` stops for resume; `FAILED` normally stops the run
unless `continue_on_error: true` is set (an explicit abort always stops).
`next_steps` supplies nested steps for control flow.

The engine calls `validate()` during workflow validation but does not
automatically validate a definition passed to `execute()`. Guard invalid
configurations in `execute()` too, returning a failed result rather than a
successful default or an unhandled exception.

The built-in shell step preserves raw `run` interpolation by default.
Per-step `strict: true` rejects expression markers in `run` during validation
and execution. Its optional `env` mapping evaluates string templates separately,
requires NUL-free string results encodable for the process environment on
POSIX, and overrides only the child environment.
`SPECKIT_WORKFLOW_DIR` remains engine-owned. This prevents workflow expression
values from becoming shell source in strict mode; it is not a sandbox or a
guarantee that an authored script handles environment data safely.
Environment bindings and inherited settings can intentionally affect executable
lookup, module loading, and runtime startup. Strict mode does not filter them;
workflow source review must cover both `run` and `env` and referenced code.

New runs persist an execution tree. Resume replays completed occurrences into
their expression contexts without calling their implementations, then continues
at the unfinished occurrence. Selected branches, custom expansions, loop
iterations, fan-out items, and bound workflow definitions therefore remain
frozen across resume. This is intentionally forward-only: new resume inputs do
not reinterpret or repeat completed work. Legacy states enter the tree once
through their saved top-level index.

The common occurrence runner owns start, checkpoint, replay, and finalization.
Step implementations return results or expansions; they do not manage persisted
lifecycle state. Internal workflow-call and registered-step paths share the
same checked transitions and post-checkpoint notifications. Per-occurrence
activity belongs to the execution tree, never to the shared step instance.

Fan-out items have independent expression contexts. Their internal results do
not enter the shared parent context; the parent receives the qualified item
result and the fan-out step's ordered `output.results`. Fan-out item aliases are
reporting-only; a `fan-in` `wait_for` targets declared step IDs (the fan-out
step's own `id`) and reads its ordered `output.results`, never a generated item
alias. A side effect performed
before its completion checkpoint can still repeat after an interruption, so the
guarantee is at-least-once rather than exactly-once.

The registry holds one shared instance per type. Concurrent `fan-out` can
invoke that instance from multiple threads: keep execution stateless and
thread-safe, with per-run data in `config` and `context`, not on `self`.

## Workflow functions

Workflow functions are a separate project-installed extension point for
expression pipe filters. A package under
`.specify/workflows/functions/<id>/` contains `function.yml` and `__init__.py`;
the manifest selects callable attributes explicitly and declares argument
bounds. Function names share a flat namespace with the immutable built-in
filter snapshot and other loaded packages. Built-in and duplicate exports are
installation and load errors; built-ins are never mutated.

The function loader clears the previous project's custom filter registrations,
validates all manifests and collisions before importing code, then imports each
package under a synthetic package name so relative imports work. A package's
exports are registered all-or-nothing and failed imports are cleaned from
`sys.modules`. Installation validates and stages files without importing them;
run, resume, workflow add, and workflow update load functions before workflow
validation. Loading executable Python is not a sandbox or trust endorsement.

Function handlers are wrapped at registration to normalize ordinary
`Exception` failures to a `ValueError` prefixed with the export name. This is
deliberately function-specific; `BaseException` is not caught and step
implementations do not gain a new recovery policy. Return values continue
through the existing expression and persistence boundaries without a separate
type whitelist. The process-global filter table is read by concurrent fan-out
work, so handlers must be stateless and thread-safe.

## Shared package installation

Step packages and function packages share their install, registry, URL and
removal mechanics instead of each owning a copy:

- `workflows/_package_install.py` owns path and symlink safety, tree walking and
  copying (no-follow, excludes, entry/byte/depth budgets), the project lock,
  publish-with-rollback, removal, and one `install_package` flow: reject
  conflicts, validate the source before creating directories, stage, re-validate
  the staged copy, then re-run every conflict check under the lock immediately
  before publishing. It is parameterized by small value objects:
  `InstallRequest` (what to install), `PackageSpec` (naming, error type and
  limits; directory, lock and staging names derive from the noun),
  `PackageRules` (the kind's locate/registry/validate/check/entry semantics) and
  `StagingOps` (copy, publish, lock; `StagingOps.standard(spec)` by default).
  Removal uses `RemoveRequest` and `RemoveHooks`.
- `workflows/_package_registry.py` provides `PackageRegistry`, the symlink-safe,
  atomically written JSON registry with rollback of in-memory state on a failed
  write. `StepRegistry` and `FunctionRegistry` only name their file, directory,
  record key and error type.
- `workflows/_archive_install.py` is the CLI flow for `--from`: URL validation,
  the untrusted-source prompt, GitHub asset resolution, download, archive
  format agreement, safe extraction and cleanup. `_commands._print_package_error`
  renders failures, including advisory notes as warnings.

A new package kind supplies a `PackageSpec`, `PackageRules`, a registry subclass
and its manifest parser; it should not copy any of the above. The step
installer keeps its established names (`_copy_package_tree`, `_replace_install`,
`_step_install_transaction`, ...) as thin bindings and builds its spec at call
time from its module limits, so existing patch points and messages are stable.
Function-specific additions stay in `function/`: manifest parsing, export-name
checks against built-ins, the registry and the package directories on disk, and
registry metadata.

## Adding a step type

1. Implement the step in its own `step/<package>/` subpackage and register
   it explicitly with a unique `type_key`. For an external package, provide
   `step.yml` with a matching `step.type_key` and a matching subclass in
   `__init__.py`; catalog discovery alone does not register the code.
2. Test valid and invalid configurations, status/output/error behavior, and
   resume or nested/concurrent execution when relevant. Registry and engine
   coverage lives in `tests/test_workflows.py`; focused step suites may live
   under `tests/workflows/`.
3. Update the [workflow step reference](https://github.github.io/spec-kit/workflow-steps/types.html) when a
   built-in step changes the YAML users can write. Keep agent-specific CLI
   dispatch in integrations rather than duplicating it in step types.


===== ARQUIVO: scripts/python/check_prerequisites.py =====
#!/usr/bin/env python3
"""Consolidated prerequisite checking script."""

from __future__ import annotations

import json
import sys
from dataclasses import dataclass
from pathlib import Path

try:
    from common import (
        FeaturePaths,
        TemplateResolutionError,
        format_speckit_command,
        get_feature_paths,
        resolve_template_content,
    )
except ImportError:  # pragma: no cover - direct execution from unusual cwd
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from common import (
        FeaturePaths,
        TemplateResolutionError,
        format_speckit_command,
        get_feature_paths,
        resolve_template_content,
    )


def _json_line(payload: object) -> str:
    # ASCII escapes keep the JSON intact on a legacy Windows stdout code page.
    return json.dumps(payload, ensure_ascii=True, separators=(",", ":")) + "\n"


HELP_TEXT = """Usage: check_prerequisites.py [OPTIONS]

Consolidated prerequisite checking for Spec-Driven Development workflow.

OPTIONS:
  --json              Output in JSON format
  --require-spec      Require spec.md to exist (for analysis phase)
  --require-tasks     Require tasks.md to exist (for implementation phase)
  --include-tasks     Include tasks.md in AVAILABLE_DOCS list
  --paths-only        Only output path variables (no prerequisite validation)
  --template NAME     Include composed template content in JSON output
  --help, -h          Show this help message

EXAMPLES:
  # Check task prerequisites (plan.md required)
  ./check_prerequisites.py --json

  # Check implementation prerequisites (plan.md + tasks.md required)
  ./check_prerequisites.py --json --require-tasks --include-tasks

  # Get feature paths only (no validation)
  ./check_prerequisites.py --paths-only

"""


@dataclass(frozen=True)
class Args:
    json_mode: bool = False
    require_spec: bool = False
    require_tasks: bool = False
    include_tasks: bool = False
    paths_only: bool = False
    template_name: str | None = None


def _parse_args(argv: list[str]) -> Args:
    json_mode = False
    require_spec = False
    require_tasks = False
    include_tasks = False
    paths_only = False
    template_name = None

    index = 0
    while index < len(argv):
        arg = argv[index]
        if arg == "--json":
            json_mode = True
        elif arg == "--require-spec":
            require_spec = True
        elif arg == "--require-tasks":
            require_tasks = True
        elif arg == "--include-tasks":
            include_tasks = True
        elif arg == "--paths-only":
            paths_only = True
        elif arg == "--template":
            index += 1
            if index >= len(argv):
                print(
                    "ERROR: --template requires a template name",
                    file=sys.stderr,
                )
                raise SystemExit(1)
            template_name = argv[index]
        elif arg in {"--help", "-h"}:
            sys.stdout.write(HELP_TEXT)
            raise SystemExit(0)
        else:
            print(
                f"ERROR: Unknown option '{arg}'. Use --help for usage information.",
                file=sys.stderr,
            )
            raise SystemExit(1)
        index += 1

    return Args(
        json_mode=json_mode,
        require_spec=require_spec,
        require_tasks=require_tasks,
        include_tasks=include_tasks,
        paths_only=paths_only,
        template_name=template_name,
    )


def _dir_has_entries(path: Path) -> bool:
    try:
        return path.is_dir() and any(path.iterdir())
    except OSError:
        return False


def _available_docs(paths: FeaturePaths, include_tasks: bool) -> list[str]:
    docs: list[str] = []
    if paths.research.is_file():
        docs.append("research.md")
    if paths.data_model.is_file():
        docs.append("data-model.md")
    if _dir_has_entries(paths.contracts_dir):
        docs.append("contracts/")
    if paths.quickstart.is_file():
        docs.append("quickstart.md")
    if include_tasks and paths.tasks.is_file():
        docs.append("tasks.md")
    return docs


def _print_paths_only(paths: FeaturePaths, json_mode: bool) -> None:
    if json_mode:
        sys.stdout.write(
            _json_line(
                {
                    "REPO_ROOT": str(paths.repo_root),
                    "BRANCH": paths.current_branch,
                    "FEATURE_DIR": str(paths.feature_dir),
                    "FEATURE_SPEC": str(paths.feature_spec),
                    "IMPL_PLAN": str(paths.impl_plan),
                    "TASKS": str(paths.tasks),
                }
            )
        )
        return

    print(f"REPO_ROOT: {paths.repo_root}")
    print(f"BRANCH: {paths.current_branch}")
    print(f"FEATURE_DIR: {paths.feature_dir}")
    print(f"FEATURE_SPEC: {paths.feature_spec}")
    print(f"IMPL_PLAN: {paths.impl_plan}")
    print(f"TASKS: {paths.tasks}")


def _status_marker(ok: bool) -> str:
    """Return the status glyph, downgraded to ASCII when stdout cannot encode it.

    On Windows sys.stdout falls back to the ANSI code page whenever it is not a
    console - a pipe or a file redirect, which is how agents and workflow steps
    invoke these scripts - and U+2713 is unencodable in cp1252, so printing it
    raised UnicodeEncodeError and aborted the report right after
    "AVAILABLE_DOCS:". "[OK]"/"[FAIL]" is the ASCII rendering these markers
    already have in-tree: see Test-FileExists in scripts/powershell/common.ps1
    and normalize_status_text in tests/parity_helpers.py.
    """
    glyph = "✓" if ok else "✗"
    try:
        glyph.encode(getattr(sys.stdout, "encoding", None) or "utf-8")
    except (LookupError, UnicodeEncodeError):
        return "[OK]" if ok else "[FAIL]"
    return glyph


def _check_file(path: Path, description: str) -> None:
    print(f"  {_status_marker(path.is_file())} {description}")


def _check_dir(path: Path, description: str) -> None:
    print(f"  {_status_marker(_dir_has_entries(path))} {description}")


def _print_text_results(paths: FeaturePaths, include_tasks: bool) -> None:
    print(f"FEATURE_DIR:{paths.feature_dir}")
    print("AVAILABLE_DOCS:")
    _check_file(paths.research, "research.md")
    _check_file(paths.data_model, "data-model.md")
    _check_dir(paths.contracts_dir, "contracts/")
    _check_file(paths.quickstart, "quickstart.md")
    if include_tasks:
        _check_file(paths.tasks, "tasks.md")


def main(argv: list[str] | None = None) -> int:
    args = _parse_args(list(argv if argv is not None else sys.argv[1:]))

    try:
        paths = get_feature_paths(
            no_persist=args.paths_only,
            script_file=Path(__file__),
        )
    except SystemExit as exc:
        if exc.code == 0:
            return 0
        print("ERROR: Failed to resolve feature paths", file=sys.stderr)
        return int(exc.code) if isinstance(exc.code, int) else 1

    if args.paths_only:
        _print_paths_only(paths, args.json_mode)
        return 0

    if not paths.feature_dir.is_dir():
        print(f"ERROR: Feature directory not found: {paths.feature_dir}", file=sys.stderr)
        print(
            f"Run {format_speckit_command('specify', paths.repo_root)} first to create the feature structure.",
            file=sys.stderr,
        )
        return 1

    if not paths.impl_plan.is_file():
        print(f"ERROR: plan.md not found in {paths.feature_dir}", file=sys.stderr)
        print(
            f"Run {format_speckit_command('plan', paths.repo_root)} first to create the implementation plan.",
            file=sys.stderr,
        )
        return 1

    if paths.impl_plan.stat().st_size == 0:
        print(f"ERROR: plan.md is empty in {paths.feature_dir}", file=sys.stderr)
        print(
            "Populate it, or remove the empty file and rerun "
            f"{format_speckit_command('plan', paths.repo_root)} "
            "with a valid plan template.",
            file=sys.stderr,
        )
        return 1

    if args.require_spec and not paths.feature_spec.is_file():
        print(f"ERROR: spec.md not found in {paths.feature_dir}", file=sys.stderr)
        print(
            f"Run {format_speckit_command('specify', paths.repo_root)} first to create the feature specification.",
            file=sys.stderr,
        )
        return 1

    if args.require_tasks and not paths.tasks.is_file():
        print(f"ERROR: tasks.md not found in {paths.feature_dir}", file=sys.stderr)
        print(
            f"Run {format_speckit_command('tasks', paths.repo_root)} first to create the task list.",
            file=sys.stderr,
        )
        return 1

    docs = _available_docs(paths, args.include_tasks)
    template_content = None
    if args.template_name:
        try:
            template_content = resolve_template_content(
                args.template_name, paths.repo_root
            )
        except TemplateResolutionError as exc:
            print(f"ERROR: {exc}", file=sys.stderr)
            return 1
        if template_content is None:
            print(
                f"ERROR: Could not resolve required {args.template_name} from "
                f"the template override stack for {paths.repo_root}",
                file=sys.stderr,
            )
            return 1

    if args.json_mode:
        payload: dict[str, object] = {
            "FEATURE_DIR": str(paths.feature_dir),
            "AVAILABLE_DOCS": docs,
        }
        if args.template_name:
            payload["TEMPLATE_CONTENT"] = template_content
        sys.stdout.write(
            _json_line(payload)
        )
    else:
        _print_text_results(paths, args.include_tasks)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())


===== ARQUIVO: scripts/python/common.py =====
"""Shared helpers for Spec Kit Python scripts."""

from __future__ import annotations

import importlib.util
import json
import os
import re
import subprocess
import sys
from dataclasses import dataclass
from functools import lru_cache
from pathlib import Path
from types import ModuleType


def _trim_trailing_separators(value: Path) -> str:
    text = str(value)
    while len(text) > 1 and text.endswith((os.sep, "/")):
        text = text[:-1]
    return text


def find_specify_root(start_dir: Path | None = None) -> Path | None:
    current = (start_dir or Path.cwd()).resolve()
    while True:
        if (current / ".specify").is_dir():
            return current
        parent = current.parent
        if parent == current:
            return None
        current = parent


def resolve_specify_init_dir() -> Path:
    raw = os.environ.get("SPECIFY_INIT_DIR", "")
    candidate = Path(raw)
    if not candidate.is_absolute():
        candidate = Path.cwd() / candidate
    try:
        init_root = candidate.resolve(strict=True)
    except OSError:
        print(
            f"ERROR: SPECIFY_INIT_DIR does not point to an existing directory: {raw}",
            file=sys.stderr,
        )
        raise SystemExit(1)
    if not init_root.is_dir():
        print(
            f"ERROR: SPECIFY_INIT_DIR does not point to an existing directory: {raw}",
            file=sys.stderr,
        )
        raise SystemExit(1)
    if not (init_root / ".specify").is_dir():
        print(
            "ERROR: SPECIFY_INIT_DIR is not a Spec Kit project "
            f"(no .specify/ directory): {init_root}",
            file=sys.stderr,
        )
        raise SystemExit(1)
    return init_root


def get_repo_root(script_file: Path | None = None) -> Path:
    if os.environ.get("SPECIFY_INIT_DIR"):
        return resolve_specify_init_dir()

    specify_root = find_specify_root()
    if specify_root is not None:
        return specify_root

    if script_file is not None:
        script_root = find_specify_root(script_file.resolve().parent)
        if script_root is not None:
            return script_root

        # Installed scripts live at .specify/scripts/python/<script>.py.
        return script_file.resolve().parents[3]
    return Path.cwd().resolve()


def get_current_branch() -> str:
    return os.environ.get("SPECIFY_FEATURE", "")


def read_feature_json_feature_directory(repo_root: Path) -> str:
    feature_json = repo_root / ".specify" / "feature.json"
    if not feature_json.is_file():
        return ""
    try:
        data = json.loads(feature_json.read_text(encoding="utf-8"))
    except (OSError, UnicodeError, json.JSONDecodeError):
        return ""
    value = data.get("feature_directory") if isinstance(data, dict) else None
    return value if isinstance(value, str) else ""


def _json_dump(data: dict[str, str]) -> str:
    return json.dumps(data, ensure_ascii=False, separators=(",", ":")) + "\n"


def persist_feature_json(repo_root: Path, feature_dir_value: str) -> None:
    # Strip the repo root prefix lexically (no resolve()) to mirror the
    # Bash/PowerShell helpers: with a symlinked <repo>/specs, resolve() would
    # escape the repo and persist a machine-specific absolute path instead of
    # the relative "specs/NNN-name" the other variants store.
    value = feature_dir_value
    relative = Path(value)
    if relative.is_absolute():
        try:
            value = relative.relative_to(repo_root).as_posix()
        except ValueError:
            value = str(relative)

    current = read_feature_json_feature_directory(repo_root)
    if current == value:
        return

    specify_dir = repo_root / ".specify"
    specify_dir.mkdir(parents=True, exist_ok=True)
    (specify_dir / "feature.json").write_bytes(
        _json_dump({"feature_directory": value}).encode("utf-8")
    )


@dataclass(frozen=True)
class FeaturePaths:
    repo_root: Path
    current_branch: str
    feature_dir: Path
    feature_spec: Path
    impl_plan: Path
    tasks: Path
    research: Path
    data_model: Path
    quickstart: Path
    contracts_dir: Path


def get_feature_paths(
    *, no_persist: bool = False, script_file: Path | None = None
) -> FeaturePaths:
    repo_root = get_repo_root(script_file)
    current_branch = get_current_branch()

    # SPECIFY_FEATURE_NO_PERSIST is the environment-level equivalent of no_persist=True,
    # letting an orchestrator (multi-agent runner, CI matrix) guarantee that no
    # script invocation in the process tree writes .specify/feature.json, even
    # scripts that don't pass no_persist themselves (#4128).
    no_persist = no_persist or os.environ.get("SPECIFY_FEATURE_NO_PERSIST", "") in ("1", "true")

    feature_dir_raw = os.environ.get("SPECIFY_FEATURE_DIRECTORY", "")
    if feature_dir_raw:
        feature_dir = Path(feature_dir_raw)
        if not feature_dir.is_absolute():
            feature_dir = repo_root / feature_dir
        if not no_persist:
            persist_feature_json(repo_root, feature_dir_raw)
    elif (repo_root / ".specify" / "feature.json").is_file():
        stored = read_feature_json_feature_directory(repo_root)
        if not stored:
            print(
                "ERROR: Feature directory not found. Set SPECIFY_FEATURE_DIRECTORY "
                "or ensure .specify/feature.json contains feature_directory.",
                file=sys.stderr,
            )
            raise SystemExit(1)
        feature_dir = Path(stored)
        if not feature_dir.is_absolute():
            feature_dir = repo_root / feature_dir
    else:
        print(
            "ERROR: Feature directory not found. Set SPECIFY_FEATURE_DIRECTORY "
            "or run the specify command to create .specify/feature.json.",
            file=sys.stderr,
        )
        raise SystemExit(1)

    if not current_branch:
        current_branch = Path(_trim_trailing_separators(feature_dir)).name

    return FeaturePaths(
        repo_root=repo_root,
        current_branch=current_branch,
        feature_dir=feature_dir,
        feature_spec=feature_dir / "spec.md",
        impl_plan=feature_dir / "plan.md",
        tasks=feature_dir / "tasks.md",
        research=feature_dir / "research.md",
        data_model=feature_dir / "data-model.md",
        quickstart=feature_dir / "quickstart.md",
        contracts_dir=feature_dir / "contracts",
    )


_SAFE_COMPONENT_PATTERN = re.compile(r"[a-z0-9-]+")


def _is_safe_component(value: object) -> bool:
    return (
        isinstance(value, str)
        and _SAFE_COMPONENT_PATTERN.fullmatch(value) is not None
    )


def _normalize_priority(value: object) -> int:
    if isinstance(value, bool):
        return 10
    try:
        priority = int(value)
    except (TypeError, ValueError, OverflowError):
        return 10
    return priority if priority >= 1 else 10


def _sorted_preset_ids(presets_dir: Path) -> list[str]:
    registry = presets_dir / ".registry"
    if registry.is_file():
        # Invalid JSON or registry shapes fall back to the directory scan below.
        try:
            data = json.loads(registry.read_text(encoding="utf-8"))
            presets = data.get("presets", {})
            return [
                pid
                for pid, meta in sorted(
                    presets.items(),
                    key=lambda kv: (
                        _normalize_priority(kv[1].get("priority"))
                        if isinstance(kv[1], dict)
                        else 10,
                        kv[0],
                    ),
                )
                if (
                    _is_safe_component(pid)
                    and isinstance(meta, dict)
                    and bool(meta.get("enabled", True))
                )
            ]
        except Exception:
            pass
    try:
        return sorted(
            p.name
            for p in presets_dir.iterdir()
            if p.is_dir() and _is_safe_component(p.name)
        )
    except OSError:
        return []


def _sorted_extension_ids(extensions_dir: Path) -> list[str]:
    registry = extensions_dir / ".registry"
    registered_ids: set[str] = set()
    extensions: dict[object, object] = {}
    if os.path.lexists(registry):
        if not registry.is_file():
            raise TemplateResolutionError(
                f"Invalid extension registry {registry}: not a regular file"
            )
        try:
            data = json.loads(registry.read_text(encoding="utf-8"))
        except (OSError, UnicodeError, json.JSONDecodeError) as exc:
            raise TemplateResolutionError(
                f"Failed to parse extension registry {registry}: {exc}"
            ) from exc
        if not isinstance(data, dict):
            raise TemplateResolutionError(
                f"Invalid extension registry {registry}: root must be a mapping"
            )
        raw_extensions = data.get("extensions", {})
        if not isinstance(raw_extensions, dict):
            raise TemplateResolutionError(
                f"Invalid extension registry {registry}: "
                "'extensions' must be a mapping"
            )
        extensions = raw_extensions
        registered_ids = {
            ext_id for ext_id in extensions if isinstance(ext_id, str)
        }

    ranked: list[tuple[int, str]] = []
    for ext_id, metadata in extensions.items():
        if (
            _is_safe_component(ext_id)
            and isinstance(metadata, dict)
            and bool(metadata.get("enabled", True))
        ):
            ranked.append((_normalize_priority(metadata.get("priority")), ext_id))

    try:
        ranked.extend(
            (10, path.name)
            for path in extensions_dir.iterdir()
            if (
                path.is_dir()
                and _is_safe_component(path.name)
                and path.name not in registered_ids
            )
        )
    except OSError:
        pass
    return [ext_id for _, ext_id in sorted(ranked)]


def _conventional_template(
    base_dir: Path, template_name: str
) -> Path | None:
    for candidate in (
        base_dir / "templates" / f"{template_name}.md",
        base_dir / f"{template_name}.md",
    ):
        if candidate.is_file():
            return candidate
    return None


def resolve_template(template_name: str, repo_root: Path) -> Path | None:
    """Resolve a template name to a file path using the priority stack.

    Order (mirrors resolve_template in scripts/bash/common.sh):
      1. .specify/templates/overrides/
      2. .specify/presets/<preset-id>/templates/ (sorted by .registry priority)
      3. .specify/extensions/<ext-id>/templates/ (hidden directories skipped)
      4. .specify/templates/ (core)
    """
    if not _is_safe_component(template_name):
        return None

    base = repo_root / ".specify" / "templates"

    override = base / "overrides" / f"{template_name}.md"
    if override.is_file():
        return override

    presets_dir = repo_root / ".specify" / "presets"
    if presets_dir.is_dir():
        for preset_id in _sorted_preset_ids(presets_dir):
            candidate = _conventional_template(
                presets_dir / preset_id, template_name
            )
            if candidate is not None:
                return candidate

    ext_dir = repo_root / ".specify" / "extensions"
    if ext_dir.is_dir():
        for extension_id in _sorted_extension_ids(ext_dir):
            ext = ext_dir / extension_id
            candidate = _conventional_template(ext, template_name)
            if candidate is not None:
                return candidate

    core = base / f"{template_name}.md"
    if core.is_file():
        return core
    return None


class TemplateResolutionError(RuntimeError):
    """Raised when template layers exist but cannot be composed safely."""


# Mirror the canonical PresetManifest contract (see src/specify_cli/presets)
# so runtime resolution rejects the same structurally malformed manifests.
_VALID_TEMPLATE_TYPES = ("template", "command", "script")
_VALID_TEMPLATE_STRATEGIES = ("replace", "prepend", "append", "wrap", "replace-section")
_VALID_SCRIPT_STRATEGIES = ("replace", "wrap")


@lru_cache(maxsize=1)
def _section_engine() -> ModuleType:
    path = Path(__file__).with_name("markdown_sections.py")
    if not path.is_file():
        path = Path(__file__).resolve().parents[2] / "src/specify_cli/markdown_sections.py"
    spec = importlib.util.spec_from_file_location("speckit_markdown_sections", path)
    if spec is None or spec.loader is None:
        raise TemplateResolutionError(f"Could not load section engine: {path}")
    module = importlib.util.module_from_spec(spec)
    try:
        spec.loader.exec_module(module)
    except OSError as exc:
        raise TemplateResolutionError(f"Could not load section engine: {path}: {exc}") from exc
    return module


def _validate_manifest_template_entry(entry: object) -> None:
    """Validate a single manifest template entry against the canonical rules."""
    if not isinstance(entry, dict):
        raise ValueError("manifest template entries must be mappings")
    if "type" not in entry or "name" not in entry or "file" not in entry:
        raise ValueError("manifest template entry missing type, name, or file")
    for field in ("type", "name", "file"):
        if not isinstance(entry[field], str):
            raise ValueError(f"manifest template {field} must be a string")
    if entry["type"] not in _VALID_TEMPLATE_TYPES:
        raise ValueError(f"invalid manifest template type '{entry['type']}'")
    strategy = entry.get("strategy", "replace")
    if not isinstance(strategy, str):
        raise ValueError("manifest template strategy must be a string")
    strategy = strategy.lower()
    if strategy not in _VALID_TEMPLATE_STRATEGIES:
        raise ValueError(f"invalid manifest template strategy '{strategy}'")
    if entry["type"] == "script" and strategy not in _VALID_SCRIPT_STRATEGIES:
        raise ValueError(
            f"invalid manifest script strategy '{strategy}'"
        )
    if strategy == "replace-section" or "selector" in entry:
        _section_engine().validate_section_selector(
            strategy, entry.get("selector"), present="selector" in entry,
        )


class _DelegatedYAMLError(Exception):
    """Raised when a SPECKIT_PYTHON_EXECUTABLE-delegated manifest parse fails."""


class _NonNativeYAMLValue:
    """Marker for a YAML value with no native JSON equivalent (e.g. a date).

    Preserves the fact that native ``yaml.safe_load`` would not have produced
    a string/int/etc. here, so callers validating field types (e.g. that
    ``file`` is a string) reject it the same way the in-process parser would,
    instead of silently accepting a stringified value.
    """

    def __repr__(self) -> str:
        return "<non-native YAML value>"


_NON_NATIVE_MARKER_KEY = "$speckit_non_native"


def _delegated_yaml_object_hook(obj: dict) -> object:
    if len(obj) == 1 and obj.get(_NON_NATIVE_MARKER_KEY) is True:
        return _NonNativeYAMLValue()
    return obj


class _DelegatedYAML:
    """``yaml.safe_load`` proxy that shells out to SPECKIT_PYTHON_EXECUTABLE.

    Used when this interpreter lacks PyYAML but SPECKIT_PYTHON_EXECUTABLE
    (or the deprecated SPECKIT_PYTHON alias) names one that has it (e.g. a
    `uv tool install` / `pipx` venv invisible to the bare `python3` a script
    is launched with). See #4443.

    Only ``_preset_template_layer`` calls this, and only the ``type``,
    ``name``, ``file``, ``strategy``, and ``selector`` fields of each ``provides.templates``
    entry are ever inspected, so the child drops every other top-level
    manifest field (e.g. free-form ``metadata``) and every other per-entry
    field (e.g. ``description``) before serializing: a valid, ignored YAML
    alias DAG in either place is otherwise unrepresentable in JSON without
    exponential blow-up on the round trip.
    """

    YAMLError = _DelegatedYAMLError

    def __init__(self, python_exe: str) -> None:
        self._python_exe = python_exe

    def safe_load(self, text: str) -> object:
        child_env = dict(os.environ, PYTHONIOENCODING="utf-8")
        try:
            proc = subprocess.run(
                [
                    self._python_exe,
                    "-c",
                    "import sys, json, yaml\n"
                    "def _default(value):\n"
                    f"    return {{'{_NON_NATIVE_MARKER_KEY}': True}}\n"
                    "def _stringify_keys(obj, stack=None):\n"
                    "    if stack is None:\n"
                    "        stack = set()\n"
                    "    if isinstance(obj, (dict, list, tuple)):\n"
                    "        if id(obj) in stack:\n"
                    f"            return {{'{_NON_NATIVE_MARKER_KEY}': True}}\n"
                    "        stack.add(id(obj))\n"
                    "        try:\n"
                    "            if isinstance(obj, dict):\n"
                    "                return {\n"
                    "                    (k if isinstance(k, (str, int, float, bool)) or k is None else str(k)): _stringify_keys(v, stack)\n"
                    "                    for k, v in obj.items()\n"
                    "                }\n"
                    "            return [_stringify_keys(v, stack) for v in obj]\n"
                    "        finally:\n"
                    "            stack.discard(id(obj))\n"
                    "    return obj\n"
                    "def _only_entry_fields(entry):\n"
                    "    if not isinstance(entry, dict):\n"
                    "        return _default(entry)\n"
                    "    fields = {}\n"
                    "    for k in ('type', 'name', 'file', 'strategy', 'selector'):\n"
                    "        if k not in entry:\n"
                    "            continue\n"
                    "        v = entry[k]\n"
                    "        fields[k] = v if isinstance(v, str) else _default(v)\n"
                    "    return fields\n"
                    "def _only_templates(data):\n"
                    "    if not isinstance(data, dict):\n"
                    "        return _default(data)\n"
                    "    if 'provides' not in data:\n"
                    "        return {}\n"
                    "    provides = data['provides']\n"
                    "    if not isinstance(provides, dict):\n"
                    "        return {'provides': _default(provides)}\n"
                    "    if 'templates' not in provides:\n"
                    "        return {'provides': {}}\n"
                    "    templates = provides['templates']\n"
                    "    if not isinstance(templates, list):\n"
                    "        return {'provides': {'templates': _default(templates)}}\n"
                    "    return {\n"
                    "        'provides': {\n"
                    "            'templates': [_only_entry_fields(e) for e in templates]\n"
                    "        }\n"
                    "    }\n"
                    "try:\n"
                    "    data = yaml.safe_load(sys.stdin.read())\n"
                    "except yaml.YAMLError as exc:\n"
                    "    print(str(exc), file=sys.stderr)\n"
                    "    sys.exit(1)\n"
                    "json.dump(_stringify_keys(_only_templates(data)), sys.stdout, default=_default)",
                ],
                input=text,
                capture_output=True,
                encoding="utf-8",
                env=child_env,
                timeout=10,
            )
        except (OSError, subprocess.TimeoutExpired) as exc:
            raise _DelegatedYAMLError(
                f"SPECKIT_PYTHON_EXECUTABLE could not parse the manifest: {exc}"
            ) from exc
        if proc.returncode != 0:
            raise _DelegatedYAMLError(
                proc.stderr.strip()
                or "SPECKIT_PYTHON_EXECUTABLE could not parse the manifest"
            )
        try:
            return json.loads(proc.stdout, object_hook=_delegated_yaml_object_hook)
        except json.JSONDecodeError as exc:
            raise _DelegatedYAMLError(
                f"SPECKIT_PYTHON_EXECUTABLE returned invalid JSON: {exc}"
            ) from exc


def _import_yaml() -> object | None:
    """Import PyYAML, delegating to SPECKIT_PYTHON_EXECUTABLE (or the
    deprecated SPECKIT_PYTHON alias) if this interpreter lacks it."""
    try:
        import yaml

        return yaml
    except ImportError:
        pass

    python_override = os.environ.get("SPECKIT_PYTHON_EXECUTABLE") or os.environ.get(
        "SPECKIT_PYTHON"
    )
    if not python_override:
        return None
    try:
        probe = subprocess.run(
            [
                python_override,
                "-c",
                "import sys, yaml\nraise SystemExit(sys.version_info.major != 3)",
            ],
            capture_output=True,
            timeout=10,
        )
    except (OSError, subprocess.TimeoutExpired):
        return None
    if probe.returncode != 0:
        return None
    return _DelegatedYAML(python_override)


def _preset_template_layer(
    preset_dir: Path, template_name: str
) -> tuple[Path, str, str | None, str] | None:
    """Return the preset template path and composition strategy."""
    manifest_path = preset_dir / "preset.yml"
    conventional = _conventional_template(preset_dir, template_name)

    if not manifest_path.is_file():
        return (conventional, "replace", None, preset_dir.name) if conventional is not None else None

    yaml = _import_yaml()
    if yaml is None:
        raise TemplateResolutionError(
            "PyYAML is required to resolve preset template composition"
        )

    try:
        manifest = yaml.safe_load(manifest_path.read_text(encoding="utf-8"))
        if not isinstance(manifest, dict):
            raise ValueError("manifest root must be a mapping")
        if "provides" not in manifest:
            raise ValueError("manifest missing provides section")
        provides = manifest["provides"]
        if not isinstance(provides, dict):
            raise ValueError("manifest provides must be a mapping")
        if "templates" not in provides:
            raise ValueError("manifest provides missing templates")
        templates = provides["templates"]
        if not isinstance(templates, list):
            raise ValueError("manifest templates must be a list")
        if not templates:
            raise ValueError("manifest must provide at least one template")
        for entry in templates:
            _validate_manifest_template_entry(entry)
        for entry in templates:
            if (
                entry.get("name") != template_name
                or entry.get("type", "template") != "template"
            ):
                continue
            file_value = entry.get("file", "")
            strategy = entry.get("strategy", "replace")
            relative = Path(file_value)
            if not relative or relative.is_absolute() or ".." in relative.parts:
                return None
            candidate = preset_dir / relative
            if not candidate.is_file():
                return None
            return candidate, strategy.lower(), entry.get("selector"), preset_dir.name
    except (OSError, UnicodeError, ValueError, yaml.YAMLError) as exc:
        raise TemplateResolutionError(
            f"Failed to parse preset manifest {manifest_path}: {exc}"
        ) from exc

    return (conventional, "replace", None, preset_dir.name) if conventional is not None else None


def resolve_template_content(template_name: str, repo_root: Path) -> str | None:
    """Resolve and compose template content through the project layer stack."""
    if not _is_safe_component(template_name):
        return None

    layers: list[tuple[Path, str, str | None, str]] = []

    def compose_from_base() -> str:
        try:
            content = layers[-1][0].read_bytes().decode("utf-8")
            for path, strategy, selector, preset in reversed(layers[:-1]):
                layer_content = path.read_bytes().decode("utf-8")
                if strategy == "prepend":
                    content = f"{layer_content}\n\n{content}"
                elif strategy == "append":
                    content = f"{content}\n\n{layer_content}"
                elif strategy == "wrap":
                    placeholder = "{CORE_TEMPLATE}"
                    if placeholder not in layer_content:
                        raise TemplateResolutionError(
                            f"Wrap layer {path} is missing {placeholder}"
                        )
                    content = layer_content.replace(placeholder, content)
                elif strategy == "replace-section":
                    try:
                        content = _section_engine().replace_section(
                            content, layer_content, selector, preset=preset,
                            contribution=str(path), artifact=template_name,
                        )
                    except ValueError as exc:
                        raise TemplateResolutionError(str(exc)) from exc
                else:
                    raise TemplateResolutionError(
                        f"Unknown template composition strategy '{strategy}' in {path}"
                    )
        except (OSError, UnicodeError) as exc:
            raise TemplateResolutionError(
                f"Failed to read template layer for '{template_name}': {exc}"
            ) from exc
        return content

    override = (
        repo_root
        / ".specify"
        / "templates"
        / "overrides"
        / f"{template_name}.md"
    )
    if override.is_file():
        layers.append((override, "replace", None, "project override"))
        return compose_from_base()

    presets_dir = repo_root / ".specify" / "presets"
    for preset_id in _sorted_preset_ids(presets_dir):
        layer = _preset_template_layer(presets_dir / preset_id, template_name)
        if layer is not None:
            layers.append(layer)
            if layer[1] == "replace":
                return compose_from_base()

    extensions_dir = repo_root / ".specify" / "extensions"
    for extension_id in _sorted_extension_ids(extensions_dir):
        extension_dir = extensions_dir / extension_id
        candidate = _conventional_template(extension_dir, template_name)
        if candidate is not None:
            layers.append((candidate, "replace", None, extension_id))
            return compose_from_base()

    core = repo_root / ".specify" / "templates" / f"{template_name}.md"
    if core.is_file():
        layers.append((core, "replace", None, "core"))
        return compose_from_base()

    if not layers:
        return None

    raise TemplateResolutionError(
        f"Template '{template_name}' has composing layers but no replace base"
    )


def get_invoke_separator(repo_root: Path) -> str:
    integration_json = repo_root / ".specify" / "integration.json"
    if not integration_json.is_file():
        return "."
    # Split the parse out of the lookup and guard the top-level shape, matching
    # read_feature_json_feature_directory above and the bash/PowerShell twins,
    # which both fall back to "." for any unusable integration.json:
    #   * a non-mapping top level ([], "forge", 42, null) is valid JSON, so
    #     json.JSONDecodeError never fires and state.get(...) raised
    #     AttributeError;
    #   * a non-UTF-8 file raises UnicodeDecodeError, which is a ValueError --
    #     not an OSError -- so it escaped the except tuple. Realistic on
    #     Windows, where PowerShell 5.1's Out-File/`>` default to UTF-16.
    try:
        state = json.loads(integration_json.read_text(encoding="utf-8"))
    except (OSError, UnicodeError, json.JSONDecodeError):
        return "."
    if not isinstance(state, dict):
        return "."
    key = state.get("default_integration") or state.get("integration") or ""
    settings = state.get("integration_settings")
    if isinstance(key, str) and isinstance(settings, dict):
        entry = settings.get(key)
        if isinstance(entry, dict) and entry.get("invoke_separator") in {".", "-"}:
            return entry["invoke_separator"]
    return "."


def format_speckit_command(command_name: str, repo_root: Path) -> str:
    separator = get_invoke_separator(repo_root)
    name = command_name.lstrip("/")
    if name.startswith("speckit."):
        name = name[len("speckit.") :]
    elif name.startswith("speckit-"):
        name = name[len("speckit-") :]
    name = name.replace(".", separator)
    return f"/speckit{separator}{name}"


===== ARQUIVO: scripts/python/create_new_feature.py =====
#!/usr/bin/env python3
"""Create a new feature directory and spec file."""

from __future__ import annotations

import datetime
import json
import os
import re
import shlex
import sys
from dataclasses import dataclass
from pathlib import Path

try:
    from common import (
        TemplateResolutionError,
        get_repo_root,
        persist_feature_json,
        resolve_template_content,
    )
except ImportError:  # pragma: no cover - direct execution from unusual cwd
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from common import (
        TemplateResolutionError,
        get_repo_root,
        persist_feature_json,
        resolve_template_content,
    )


def _json_line(payload: object) -> str:
    return json.dumps(payload, ensure_ascii=False, separators=(",", ":")) + "\n"


_STOP_WORDS = frozenset(
    """
    i a an the to for of in on at by with from is are was were be been being
    have has had do does did will would should could can may might must shall
    this that these those my your our their want need add get set
    """.split()
)

_MAX_BRANCH_LENGTH = 244
_MAX_FEATURE_NUMBER = 2**63 - 1
_ASCII_LOWER = str.maketrans(
    "ABCDEFGHIJKLMNOPQRSTUVWXYZ", "abcdefghijklmnopqrstuvwxyz"
)


def _int64_from_digits(value: str) -> int | None:
    normalized = value.lstrip("0") or "0"
    maximum = str(_MAX_FEATURE_NUMBER)
    if len(normalized) > len(maximum) or (
        len(normalized) == len(maximum) and normalized > maximum
    ):
        return None
    return int(normalized, 10)


def _persistence_assignments(
    branch_name: str, feature_dir: str, *, powershell: bool
) -> tuple[str, str]:
    if powershell:
        quoted_branch = "'" + branch_name.replace("'", "''") + "'"
        quoted_dir = "'" + feature_dir.replace("'", "''") + "'"
        return (
            f"$env:SPECIFY_FEATURE = {quoted_branch}",
            f"$env:SPECIFY_FEATURE_DIRECTORY = {quoted_dir}",
        )
    return (
        f"export SPECIFY_FEATURE={shlex.quote(branch_name)}",
        f"export SPECIFY_FEATURE_DIRECTORY={shlex.quote(feature_dir)}",
    )


def _usage(argv0: str) -> str:
    return (
        f"Usage: {argv0} [--json] [--dry-run] [--allow-existing-branch] "
        "[--short-name <name>] [--number N] [--timestamp] <feature_description>"
    )


def _help_text(argv0: str) -> str:
    return f"""{_usage(argv0)}

Options:
  --json              Output in JSON format
  --dry-run           Compute feature name and paths without creating directories or files
  --allow-existing-branch  Reuse an existing feature directory if it already exists
  --short-name <name> Provide a custom short name (2-4 words) for the feature
  --number N          Prefer a feature number (auto-corrected if its specs prefix exists)
  --timestamp         Use timestamp prefix (YYYYMMDD-HHMMSS) instead of sequential numbering
  --help, -h          Show this help message

Examples:
  {argv0} 'Add user authentication system' --short-name 'user-auth'
  {argv0} 'Implement OAuth2 integration for API' --number 5
  {argv0} --timestamp --short-name 'user-auth' 'Add user authentication'
"""


@dataclass(frozen=True)
class Args:
    json_mode: bool = False
    dry_run: bool = False
    allow_existing: bool = False
    short_name: str = ""
    branch_number: str = ""
    use_timestamp: bool = False
    description: str = ""


def _parse_args(argv: list[str], argv0: str) -> Args:
    json_mode = False
    dry_run = False
    allow_existing = False
    short_name = ""
    branch_number = ""
    use_timestamp = False
    rest: list[str] = []

    i = 0
    while i < len(argv):
        arg = argv[i]
        if arg == "--json":
            json_mode = True
        elif arg == "--dry-run":
            dry_run = True
        elif arg == "--allow-existing-branch":
            allow_existing = True
        elif arg in {"--short-name", "--number"}:
            if i + 1 >= len(argv) or argv[i + 1].startswith("--"):
                print(f"Error: {arg} requires a value", file=sys.stderr)
                raise SystemExit(1)
            i += 1
            if arg == "--short-name":
                short_name = argv[i]
            else:
                branch_number = argv[i]
        elif arg == "--timestamp":
            use_timestamp = True
        elif arg in {"--help", "-h"}:
            sys.stdout.write(_help_text(argv0))
            raise SystemExit(0)
        else:
            rest.append(arg)
        i += 1

    description = " ".join(rest).strip()
    if not description:
        if rest:
            print(
                "Error: Feature description cannot be empty or contain only whitespace",
                file=sys.stderr,
            )
        else:
            print(_usage(argv0), file=sys.stderr)
        raise SystemExit(1)

    return Args(
        json_mode=json_mode,
        dry_run=dry_run,
        allow_existing=allow_existing,
        short_name=short_name,
        branch_number=branch_number,
        use_timestamp=use_timestamp,
        description=description,
    )


def _clean_branch_name(name: str) -> str:
    cleaned = _unicode_words(name, "-")
    cleaned = re.sub(r"-+", "-", cleaned)
    return cleaned.strip("-")


def _unicode_words(name: str, separator: str) -> str:
    return "".join(
        char if char.isalpha() or char.isdecimal() else separator
        for char in name.translate(_ASCII_LOWER)
    )


def _generate_branch_name(description: str) -> str:
    clean = _unicode_words(description, " ")
    meaningful: list[str] = []
    for word in clean.split():
        if word in _STOP_WORDS:
            continue
        if len(word) >= 3 or not word.isascii():
            meaningful.append(word)
        # Keep short words that appear as an uppercase acronym in the original,
        # mirroring the bash twin's case-sensitive `grep -qw` check.
        elif re.search(
            rf"(?<![0-9A-Za-z_]){re.escape(word.upper())}(?![0-9A-Za-z_])",
            description,
        ):
            meaningful.append(word)

    if meaningful:
        max_words = 4 if len(meaningful) == 4 else 3
        return "-".join(meaningful[:max_words])

    cleaned = _clean_branch_name(description)
    return "-".join([part for part in cleaned.split("-") if part][:3])


def _get_highest_from_specs(specs_dir: Path) -> int:
    highest = 0
    if not specs_dir.is_dir():
        return highest
    for entry in specs_dir.iterdir():
        if not entry.is_dir():
            continue
        name = entry.name
        # Match sequential prefixes (>=3 digits), but skip timestamp dirs.
        if re.match(r"^[0-9]{3,}-", name) and not re.match(
            r"^[0-9]{8}-[0-9]{6}-", name
        ):
            number = _int64_from_digits(re.match(r"^[0-9]+", name).group())
            if number is not None:
                highest = max(highest, number)
    return highest


def _fit_branch_name(feature_num: str, branch_suffix: str) -> str:
    """Fit a feature prefix and suffix within GitHub's branch-name limit."""
    branch_name = f"{feature_num}-{branch_suffix}"
    if len(branch_name.encode("utf-8")) <= _MAX_BRANCH_LENGTH:
        return branch_name

    max_suffix_length = _MAX_BRANCH_LENGTH - (len(feature_num) + 1)
    truncated_suffix = branch_suffix.encode("utf-8")[:max_suffix_length].decode(
        "utf-8", errors="ignore"
    ).rstrip("-")
    return f"{feature_num}-{truncated_suffix}"


def _spec_prefix_exists(specs_dir: Path, feature_num: str) -> bool:
    """Return whether a spec directory owns the given numeric prefix."""
    try:
        return any(
            entry.is_dir() and entry.name.startswith(f"{feature_num}-")
            for entry in specs_dir.iterdir()
        )
    except OSError:
        # Match Bash globbing and PowerShell's ErrorAction=SilentlyContinue.
        return False


def _has_spec_prefix_conflict(
    specs_dir: Path,
    feature_num: str,
    requested_dir: Path,
    *,
    allow_existing: bool,
) -> bool:
    """Return whether another spec directory owns the requested prefix."""
    if allow_existing and requested_dir.is_dir():
        return False

    return _spec_prefix_exists(specs_dir, feature_num)


def main(argv: list[str] | None = None) -> int:
    argv0 = sys.argv[0]
    args = _parse_args(list(argv if argv is not None else sys.argv[1:]), argv0)

    repo_root = get_repo_root(Path(__file__))
    specs_dir = repo_root / "specs"
    if not args.dry_run:
        specs_dir.mkdir(parents=True, exist_ok=True)

    if args.short_name:
        branch_suffix = _clean_branch_name(args.short_name)
    else:
        branch_suffix = _generate_branch_name(args.description)

    if not branch_suffix:
        print(
            "[specify] Warning: Feature name is empty after removing unsupported characters. "
            "Use --short-name with letters or digits (for example, user-auth).",
            file=sys.stderr,
        )

    branch_number = args.branch_number
    if args.use_timestamp and branch_number:
        print(
            "[specify] Warning: --number is ignored when --timestamp is used",
            file=sys.stderr,
        )
        branch_number = ""

    if args.use_timestamp:
        feature_num = datetime.datetime.now().strftime("%Y%m%d-%H%M%S")
    else:
        if branch_number:
            # Mirrors bash: $((10#$BRANCH_NUMBER)) only accepts unsigned
            # decimal digits, rejecting signs, whitespace, and other
            # characters that int() would otherwise tolerate.
            if not re.fullmatch(r"[0-9]+", branch_number):
                print(
                    "Error: --number must be an unsigned integer, "
                    f"got '{branch_number}'",
                    file=sys.stderr,
                )
                return 1
            number = _int64_from_digits(branch_number)
            if number is None:
                print(
                    "Error: --number must be between 0 and "
                    f"{_MAX_FEATURE_NUMBER}, got '{branch_number}'",
                    file=sys.stderr,
                )
                return 1
        else:
            number = _get_highest_from_specs(specs_dir) + 1
        if number > _MAX_FEATURE_NUMBER:
            rejected_number = branch_number or str(number)
            number_label = "--number" if branch_number else "feature number"
            print(
                f"Error: {number_label} must be between 0 and "
                f"{_MAX_FEATURE_NUMBER}, got '{rejected_number}'",
                file=sys.stderr,
            )
            return 1
        feature_num = f"{number:03d}"

        # Treat an explicit number as a preference when its prefix is already used
        # by a feature directory. Auto-detected numbers are already conflict-free.
        if branch_number:
            requested_branch_name = _fit_branch_name(feature_num, branch_suffix)
            requested_dir = specs_dir / requested_branch_name
            spec_conflict = _has_spec_prefix_conflict(
                specs_dir,
                feature_num,
                requested_dir,
                allow_existing=args.allow_existing,
            )
            if spec_conflict:
                requested_num = feature_num
                number = _get_highest_from_specs(specs_dir)
                while True:
                    number += 1
                    if number > _MAX_FEATURE_NUMBER:
                        print(
                            f"Error: feature number must be between 0 and "
                            f"{_MAX_FEATURE_NUMBER}, got '{number}'",
                            file=sys.stderr,
                        )
                        return 1
                    feature_num = f"{number:03d}"
                    if not _spec_prefix_exists(specs_dir, feature_num):
                        break
                print(
                    f"[specify] Warning: --number {requested_num} conflicts with "
                    f"an existing spec directory; using {feature_num} instead",
                    file=sys.stderr,
                )

    max_suffix_length = _MAX_BRANCH_LENGTH - (len(feature_num) + 1)
    if max_suffix_length <= 0:
        print("Error: feature number is too long for a branch name", file=sys.stderr)
        return 1

    original_branch_name = f"{feature_num}-{branch_suffix}"
    branch_name = _fit_branch_name(feature_num, branch_suffix)

    # GitHub enforces a 244-byte limit on branch names.
    if branch_name != original_branch_name:
        print(
            "[specify] Warning: Branch name exceeded GitHub's 244-byte limit",
            file=sys.stderr,
        )
        print(
            f"[specify] Original: {original_branch_name} "
            f"({len(original_branch_name.encode('utf-8'))} bytes)",
            file=sys.stderr,
        )
        print(
            f"[specify] Truncated to: {branch_name} "
            f"({len(branch_name.encode('utf-8'))} bytes)",
            file=sys.stderr,
        )

    feature_dir = specs_dir / branch_name
    spec_file = feature_dir / "spec.md"

    if not args.dry_run:
        if feature_dir.is_dir() and not args.allow_existing:
            if args.use_timestamp:
                print(
                    f"Error: Feature directory '{feature_dir}' already exists. "
                    "Rerun to get a new timestamp or use a different --short-name.",
                    file=sys.stderr,
                )
            else:
                print(
                    f"Error: Feature directory '{feature_dir}' already exists. "
                    "Please use a different feature name or specify a different "
                    "number with --number.",
                    file=sys.stderr,
                )
            return 1

        template_content = None
        needs_spec = not spec_file.is_file()
        if needs_spec:
            try:
                template_content = resolve_template_content(
                    "spec-template", repo_root
                )
            except TemplateResolutionError as exc:
                print(f"Error: {exc}", file=sys.stderr)
                return 1

        feature_dir.mkdir(parents=True, exist_ok=True)

        if needs_spec:
            if template_content is not None:
                # Fill the literal [DATE] placeholder with today's local date (#4335).
                template_content = template_content.replace(
                    "[DATE]", datetime.date.today().isoformat()
                )
                spec_file.write_bytes(template_content.encode("utf-8"))
            else:
                print(
                    "Warning: Spec template not found; created empty spec file",
                    file=sys.stderr,
                )
                spec_file.touch()

        # Persist to .specify/feature.json so downstream commands can find the
        # feature, unless the orchestrator opted out via SPECIFY_FEATURE_NO_PERSIST (#4129).
        if os.environ.get("SPECIFY_FEATURE_NO_PERSIST", "") not in ("1", "true"):
            persist_feature_json(repo_root, f"specs/{branch_name}")

        # Inform the user how to set feature state in their own shell.
        feature_assignment, directory_assignment = _persistence_assignments(
            branch_name,
            str(feature_dir),
            powershell=sys.platform == "win32",
        )
        print(f"# To persist: {feature_assignment}", file=sys.stderr)
        print(f"#              {directory_assignment}", file=sys.stderr)

    if args.json_mode:
        payload: dict[str, object] = {
            "BRANCH_NAME": branch_name,
            "SPEC_FILE": str(spec_file),
            "FEATURE_NUM": feature_num,
        }
        if args.dry_run:
            payload["DRY_RUN"] = True
        sys.stdout.write(_json_line(payload))
    else:
        print(f"BRANCH_NAME: {branch_name}")
        print(f"SPEC_FILE: {spec_file}")
        print(f"FEATURE_NUM: {feature_num}")
        if not args.dry_run:
            print(f"# To persist in your shell: {feature_assignment}")
            print(f"#                           {directory_assignment}")
    return 0


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    raise SystemExit(main())


===== ARQUIVO: scripts/python/resolve_template.py =====
#!/usr/bin/env python3
"""Resolve composed template content from the project template stack."""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

try:
    from common import (
        TemplateResolutionError,
        get_repo_root,
        resolve_template_content,
    )
except ImportError:  # pragma: no cover - direct execution from unusual cwd
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from common import (
        TemplateResolutionError,
        get_repo_root,
        resolve_template_content,
    )


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("template_name")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args(argv)

    repo_root = get_repo_root(Path(__file__))
    try:
        content = resolve_template_content(args.template_name, repo_root)
    except TemplateResolutionError as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        return 1
    if content is None:
        print(
            f"ERROR: Could not resolve required {args.template_name} from the "
            f"template override stack for {repo_root}",
            file=sys.stderr,
        )
        return 1

    if args.json:
        print(
            json.dumps(
                {
                    "TEMPLATE_NAME": args.template_name,
                    "TEMPLATE_CONTENT": content,
                },
                # ASCII escapes keep the JSON intact on a legacy Windows stdout code page.
                ensure_ascii=True,
                separators=(",", ":"),
            )
        )
    else:
        buffer = getattr(sys.stdout, "buffer", None)
        if buffer is not None:
            sys.stdout.flush()
            buffer.write(content.encode("utf-8"))
            buffer.flush()
        else:
            sys.stdout.write(content)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())


===== ARQUIVO: scripts/python/setup_plan.py =====
#!/usr/bin/env python3
"""Setup implementation plan for a feature."""

from __future__ import annotations

import datetime
import json
import sys
from pathlib import Path

try:
    from common import (
        TemplateResolutionError,
        get_feature_paths,
        resolve_template_content,
    )
except ImportError:  # pragma: no cover - direct execution from unusual cwd
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from common import (
        TemplateResolutionError,
        get_feature_paths,
        resolve_template_content,
    )


def _json_line(payload: object) -> str:
    # ASCII escapes keep the JSON intact on a legacy Windows stdout code page.
    return json.dumps(payload, ensure_ascii=True, separators=(",", ":")) + "\n"


def _help_text(argv0: str) -> str:
    return f"""Usage: {argv0} [--json]
  --json    Output results in JSON format
  --help    Show this help message
"""


def main(argv: list[str] | None = None) -> int:
    args = list(argv if argv is not None else sys.argv[1:])
    json_mode = False
    for arg in args:
        if arg == "--json":
            json_mode = True
        elif arg in {"--help", "-h"}:
            sys.stdout.write(_help_text(sys.argv[0]))
            return 0
        else:
            print(f"ERROR: Unknown option '{arg}'", file=sys.stderr)
            return 1

    try:
        paths = get_feature_paths(script_file=Path(__file__))
    except SystemExit as exc:
        if exc.code == 0:
            return 0
        print("ERROR: Failed to resolve feature paths", file=sys.stderr)
        return int(exc.code) if isinstance(exc.code, int) else 1

    paths.feature_dir.mkdir(parents=True, exist_ok=True)

    # Status messages go to stderr in JSON mode so stdout stays pure JSON.
    status_stream = sys.stderr if json_mode else sys.stdout
    if paths.impl_plan.is_file():
        print(
            f"Plan already exists at {paths.impl_plan}, skipping template copy",
            file=status_stream,
        )
    else:
        try:
            template_content = resolve_template_content("plan-template", paths.repo_root)
        except TemplateResolutionError as exc:
            print(f"Error: {exc}", file=sys.stderr)
            return 1
        if template_content is not None:
            if template_content == "":
                print(
                    "ERROR: Plan template is empty; no new plan.md was created.",
                    file=sys.stderr,
                )
                print(
                    "Restore a valid plan template and rerun plan setup.",
                    file=sys.stderr,
                )
                return 1
            # Fill the literal [DATE] placeholder with today's local date (#4335).
            template_content = template_content.replace(
                "[DATE]", datetime.date.today().isoformat()
            )
            paths.impl_plan.write_bytes(template_content.encode("utf-8"))
            print(f"Copied plan template to {paths.impl_plan}", file=status_stream)
        else:
            print(
                "ERROR: Plan template not found; no new plan.md was created.",
                file=sys.stderr,
            )
            print(
                "Restore a valid plan template and rerun plan setup.",
                file=sys.stderr,
            )
            return 1

    if json_mode:
        sys.stdout.write(
            _json_line(
                {
                    "FEATURE_SPEC": str(paths.feature_spec),
                    "IMPL_PLAN": str(paths.impl_plan),
                    "FEATURE_DIR": str(paths.feature_dir),
                    "BRANCH": paths.current_branch,
                }
            )
        )
    else:
        print(f"FEATURE_SPEC: {paths.feature_spec}")
        print(f"IMPL_PLAN: {paths.impl_plan}")
        print(f"FEATURE_DIR: {paths.feature_dir}")
        print(f"BRANCH: {paths.current_branch}")
    return 0


def _configure_utf8_streams() -> None:
    for stream in (sys.stdout, sys.stderr):
        reconfigure = getattr(stream, "reconfigure", None)
        if callable(reconfigure):
            try:
                reconfigure(encoding="utf-8", errors="backslashreplace")
            except (AttributeError, OSError, ValueError):
                pass


if __name__ == "__main__":
    _configure_utf8_streams()
    raise SystemExit(main())


===== ARQUIVO: scripts/python/setup_tasks.py =====
#!/usr/bin/env python3
"""Check tasks prerequisites and resolve the tasks template."""

from __future__ import annotations

import json
import sys
from pathlib import Path

try:
    from common import (
        FeaturePaths,
        TemplateResolutionError,
        format_speckit_command,
        get_feature_paths,
        resolve_template,
        resolve_template_content,
    )
except ImportError:  # pragma: no cover - direct execution from unusual cwd
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from common import (
        FeaturePaths,
        TemplateResolutionError,
        format_speckit_command,
        get_feature_paths,
        resolve_template,
        resolve_template_content,
    )


def _json_line(payload: object) -> str:
    # ASCII escapes keep the JSON intact on a legacy Windows stdout code page.
    return json.dumps(payload, ensure_ascii=True, separators=(",", ":")) + "\n"


def _help_text(argv0: str) -> str:
    return f"""Usage: {argv0} [--json]
  --json    Output results in JSON format
  --help    Show this help message
"""


def _dir_has_entries(path: Path) -> bool:
    try:
        return path.is_dir() and any(path.iterdir())
    except OSError:
        return False


def _available_docs(paths: FeaturePaths) -> list[str]:
    docs: list[str] = []
    if paths.research.is_file():
        docs.append("research.md")
    if paths.data_model.is_file():
        docs.append("data-model.md")
    if _dir_has_entries(paths.contracts_dir):
        docs.append("contracts/")
    if paths.quickstart.is_file():
        docs.append("quickstart.md")
    return docs


def _status_marker(ok: bool) -> str:
    """Return the status glyph, downgraded to ASCII when stdout cannot encode it.

    On Windows sys.stdout falls back to the ANSI code page whenever it is not a
    console - a pipe or a file redirect, which is how agents and workflow steps
    invoke these scripts - and U+2713 is unencodable in cp1252, so printing it
    raised UnicodeEncodeError and aborted the report mid-listing.
    "[OK]"/"[FAIL]" is the ASCII rendering these markers already have in-tree:
    see Test-FileExists in scripts/powershell/common.ps1 and
    normalize_status_text in tests/parity_helpers.py.
    """
    glyph = "✓" if ok else "✗"
    try:
        glyph.encode(getattr(sys.stdout, "encoding", None) or "utf-8")
    except (LookupError, UnicodeEncodeError):
        return "[OK]" if ok else "[FAIL]"
    return glyph


def _check_file(path: Path, description: str) -> None:
    print(f"  {_status_marker(path.is_file())} {description}")


def _check_dir(path: Path, description: str) -> None:
    print(f"  {_status_marker(_dir_has_entries(path))} {description}")


def main(argv: list[str] | None = None) -> int:
    json_mode = False
    for arg in list(argv if argv is not None else sys.argv[1:]):
        if arg == "--json":
            json_mode = True
        elif arg in {"--help", "-h"}:
            sys.stdout.write(_help_text(sys.argv[0]))
            return 0
        else:
            print(f"ERROR: Unknown option '{arg}'", file=sys.stderr)
            return 1

    try:
        paths = get_feature_paths(script_file=Path(__file__))
    except SystemExit as exc:
        if exc.code == 0:
            return 0
        print("ERROR: Failed to resolve feature paths", file=sys.stderr)
        return int(exc.code) if isinstance(exc.code, int) else 1

    if not paths.impl_plan.is_file():
        print(f"ERROR: plan.md not found in {paths.feature_dir}", file=sys.stderr)
        print(
            f"Run {format_speckit_command('plan', paths.repo_root)} first to create the implementation plan.",
            file=sys.stderr,
        )
        return 1

    if not paths.feature_spec.is_file():
        print(f"ERROR: spec.md not found in {paths.feature_dir}", file=sys.stderr)
        print(
            f"Run {format_speckit_command('specify', paths.repo_root)} first to create the feature structure.",
            file=sys.stderr,
        )
        return 1

    docs = _available_docs(paths)

    try:
        tasks_template_content = resolve_template_content(
            "tasks-template", paths.repo_root
        )
    except TemplateResolutionError as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        return 1
    if tasks_template_content is None:
        print(
            "ERROR: Could not resolve required tasks-template from the template "
            f"override stack for {paths.repo_root}",
            file=sys.stderr,
        )
        print(
            "Template 'tasks-template' was not found in any supported location "
            "(overrides, presets, extensions, or shared core). Add an override at "
            ".specify/templates/overrides/tasks-template.md, or run 'specify init' "
            "/ reinstall shared infra to restore the core "
            ".specify/templates/tasks-template.md template.",
            file=sys.stderr,
        )
        return 1

    if json_mode:
        tasks_template = resolve_template("tasks-template", paths.repo_root)
        sys.stdout.write(
            _json_line(
                {
                    "FEATURE_DIR": str(paths.feature_dir),
                    "AVAILABLE_DOCS": docs,
                    "TASKS_TEMPLATE": str(tasks_template) if tasks_template else "",
                    "TASKS_TEMPLATE_CONTENT": tasks_template_content,
                }
            )
        )
    else:
        tasks_template = resolve_template("tasks-template", paths.repo_root)
        print(f"FEATURE_DIR: {paths.feature_dir}")
        print(f"TASKS_TEMPLATE: {tasks_template or 'not found'}")
        print("AVAILABLE_DOCS:")
        _check_file(paths.research, "research.md")
        _check_file(paths.data_model, "data-model.md")
        _check_dir(paths.contracts_dir, "contracts/")
        _check_file(paths.quickstart, "quickstart.md")
    return 0


def _configure_utf8_streams() -> None:
    for stream in (sys.stdout, sys.stderr):
        reconfigure = getattr(stream, "reconfigure", None)
        if callable(reconfigure):
            try:
                reconfigure(encoding="utf-8", errors="backslashreplace")
            except (AttributeError, OSError, ValueError):
                pass


if __name__ == "__main__":
    _configure_utf8_streams()
    raise SystemExit(main())


===== ARQUIVO: scripts/bash/resolve-template.sh =====
#!/usr/bin/env bash

set -e

SCRIPT_DIR="$(CDPATH="" cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/common.sh"

JSON_MODE=false
TEMPLATE_NAME=""

for arg in "$@"; do
    case "$arg" in
        --json) JSON_MODE=true ;;
        --help|-h)
            echo "Usage: $0 <template-name> [--json]"
            exit 0
            ;;
        -*)
            echo "ERROR: Unknown option '$arg'" >&2
            exit 1
            ;;
        *)
            if [[ -n "$TEMPLATE_NAME" ]]; then
                echo "ERROR: Unexpected argument '$arg'" >&2
                exit 1
            fi
            TEMPLATE_NAME="$arg"
            ;;
    esac
done

if [[ -z "$TEMPLATE_NAME" ]]; then
    echo "ERROR: Template name is required" >&2
    exit 1
fi

REPO_ROOT=$(get_repo_root)
if TEMPLATE_CONTENT=$(resolve_template_content "$TEMPLATE_NAME" "$REPO_ROOT"; status=$?; printf x; exit "$status"); then
    TEMPLATE_CONTENT="${TEMPLATE_CONTENT%x}"
else
    echo "ERROR: Could not resolve required $TEMPLATE_NAME from the template override stack for $REPO_ROOT" >&2
    exit 1
fi

if $JSON_MODE; then
    if has_jq; then
        jq -cn \
            --arg template_name "$TEMPLATE_NAME" \
            --arg template_content "$TEMPLATE_CONTENT" \
            '{TEMPLATE_NAME:$template_name,TEMPLATE_CONTENT:$template_content}'
    else
        printf '{"TEMPLATE_NAME":"%s","TEMPLATE_CONTENT":"%s"}\n' \
            "$(json_escape "$TEMPLATE_NAME")" "$(json_escape "$TEMPLATE_CONTENT")"
    fi
else
    printf '%s' "$TEMPLATE_CONTENT"
fi


===== ARQUIVO: scripts/bash/setup-plan.sh =====
#!/usr/bin/env bash

set -e

# Parse command line arguments
JSON_MODE=false

for arg in "$@"; do
    case "$arg" in
        --json)
            JSON_MODE=true
            ;;
        --help|-h)
            echo "Usage: $0 [--json]"
            echo "  --json    Output results in JSON format"
            echo "  --help    Show this help message"
            exit 0
            ;;
        *)
            echo "ERROR: Unknown option '$arg'" >&2
            exit 1
            ;;
    esac
done

# Get script directory and load common functions
SCRIPT_DIR="$(CDPATH="" cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/common.sh"

# Get all paths and variables from common functions
_paths_output=$(get_feature_paths) || { echo "ERROR: Failed to resolve feature paths" >&2; exit 1; }
eval "$_paths_output"
unset _paths_output

# Ensure the feature directory exists
mkdir -p "$FEATURE_DIR"

# Copy plan template if plan doesn't already exist
if [[ -f "$IMPL_PLAN" ]]; then
    if $JSON_MODE; then
        echo "Plan already exists at $IMPL_PLAN, skipping template copy" >&2
    else
        echo "Plan already exists at $IMPL_PLAN, skipping template copy"
    fi
else
    template_file=$(mktemp)
    trap 'rm -f "$template_file"' EXIT
    if resolve_template_content "plan-template" "$REPO_ROOT" > "$template_file"; then
        if [[ ! -s "$template_file" ]]; then
            echo "ERROR: Plan template is empty; no new plan.md was created." >&2
            echo "Restore a valid plan template and rerun plan setup." >&2
            exit 1
        fi
        # Fill the literal [DATE] placeholder with today's local date (#4335).
        # The sentinel keeps trailing newlines; parameter expansion keeps the
        # template text literal and the escaped brackets match only the token.
        plan_content=$(cat "$template_file"; status=$?; printf x; exit "$status")
        plan_content=${plan_content%x}
        plan_today=$(date +%Y-%m-%d)
        plan_content=${plan_content//\[DATE\]/$plan_today}
        printf '%s' "$plan_content" > "$IMPL_PLAN"
        if $JSON_MODE; then
            echo "Copied plan template to $IMPL_PLAN" >&2
        else
            echo "Copied plan template to $IMPL_PLAN"
        fi
    else
        resolve_status=$?
        if [ "$resolve_status" -ne 1 ]; then
            exit "$resolve_status"
        fi
        echo "ERROR: Plan template not found; no new plan.md was created." >&2
        echo "Restore a valid plan template and rerun plan setup." >&2
        exit 1
    fi
fi

# Output results
if $JSON_MODE; then
    if has_jq; then
        jq -cn \
            --arg feature_spec "$FEATURE_SPEC" \
            --arg impl_plan "$IMPL_PLAN" \
            --arg feature_dir "$FEATURE_DIR" \
            --arg branch "$CURRENT_BRANCH" \
            '{FEATURE_SPEC:$feature_spec,IMPL_PLAN:$impl_plan,FEATURE_DIR:$feature_dir,BRANCH:$branch}'
    else
        printf '{"FEATURE_SPEC":"%s","IMPL_PLAN":"%s","FEATURE_DIR":"%s","BRANCH":"%s"}\n' \
            "$(json_escape "$FEATURE_SPEC")" "$(json_escape "$IMPL_PLAN")" "$(json_escape "$FEATURE_DIR")" "$(json_escape "$CURRENT_BRANCH")"
    fi
else
    echo "FEATURE_SPEC: $FEATURE_SPEC"
    echo "IMPL_PLAN: $IMPL_PLAN"
    echo "FEATURE_DIR: $FEATURE_DIR"
    echo "BRANCH: $CURRENT_BRANCH"
fi


===== ARQUIVO: extensions/git/commands/speckit.git.initialize.md =====
---
description: "Initialize a Git repository with an initial commit"
---

# Initialize Git Repository

Initialize a Git repository in the current project directory if one does not already exist.

## Execution

Run the appropriate script from the project root:

- **Bash**: `.specify/extensions/git/scripts/bash/initialize-repo.sh`
- **PowerShell**: `.specify/extensions/git/scripts/powershell/initialize-repo.ps1`

If the extension scripts are not found, fall back to:
- **Bash**: `git init && git add . && git commit -m "Initial commit from Specify template"`
- **PowerShell**: `git init; git add .; git commit -m "Initial commit from Specify template"`

The script handles all checks internally:
- Skips if Git is not available
- Skips if already inside a Git repository
- Runs `git init`, `git add .`, and `git commit` with an initial commit message

## Customization

Replace the script to add project-specific Git initialization steps:
- Custom `.gitignore` templates
- Default branch naming (`git config init.defaultBranch`)
- Git LFS setup
- Git hooks installation
- Commit signing configuration
- Git Flow initialization

## Output

On success:
- `[OK] Git repository initialized`

## Graceful Degradation

If Git is not installed:
- Warn the user
- Skip repository initialization
- The project continues to function without Git (specs can still be created under `specs/`)

If Git is installed but `git init`, `git add .`, or `git commit` fails:
- Surface the error to the user
- Stop this command rather than continuing with a partially initialized repository

