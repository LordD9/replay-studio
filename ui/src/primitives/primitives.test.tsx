import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { MemoryRouter } from "react-router";
import { afterEach, describe, expect, it, vi } from "vitest";
import { factionOf } from "../games";
import { LocaleProvider } from "../i18n";
import {
  Badge,
  Button,
  ButtonLink,
  Card,
  Choice,
  EmptyState,
  ErrorState,
  Input,
  Loading,
  Select,
  Skeleton,
  Tabs,
  ToastProvider,
  Toggle,
  Tooltip,
  useToast,
} from ".";

describe("Button", () => {
  it("is a plain button of the chosen variant, never a form submit by accident", async () => {
    const onClick = vi.fn();
    render(
      <>
        <Button onClick={onClick}>Go</Button>
        <Button variant="danger" size="sm" disabled>
          Delete
        </Button>
      </>,
    );
    const go = screen.getByRole("button", { name: "Go" });
    expect(go).toHaveAttribute("type", "button");
    expect(go).toHaveClass("btn btn-primary");
    await userEvent.click(go);
    expect(onClick).toHaveBeenCalledOnce();
    expect(screen.getByRole("button", { name: "Delete" })).toHaveClass("btn-danger btn-sm");
    expect(screen.getByRole("button", { name: "Delete" })).toBeDisabled();
  });

  it("styles a link like a button", () => {
    render(
      <MemoryRouter>
        <ButtonLink to="/" variant="ghost">
          Home
        </ButtonLink>
      </MemoryRouter>,
    );
    expect(screen.getByRole("link", { name: "Home" })).toHaveClass("btn btn-ghost");
  });
});

describe("Card", () => {
  it("renders as the element asked for, with its tone stripe", () => {
    render(
      <Card as="aside" tone="warn" aria-label="Note">
        Text
      </Card>,
    );
    expect(screen.getByRole("complementary", { name: "Note" })).toHaveClass(
      "card card-tone tone-warn",
    );
  });
});

describe("Badge", () => {
  it("names a result, a tier and a faction in the reader's language", () => {
    localStorage.setItem("replay-studio-locale", "fr");
    render(
      <LocaleProvider>
        <Badge kind="result" game="dow4" outcome="loss" />
        <Badge kind="tier" tone="warn" />
        <Badge kind="faction" faction={factionOf("dow4", "orks")} you ai />
      </LocaleProvider>,
    );
    expect(screen.getByText("Défaite")).toHaveClass("badge-result result-loss");
    expect(screen.getByText("Attention")).toHaveClass("badge-tier tone-warn");
    const orks = screen.getByText("Orks").parentElement;
    expect(orks).toHaveTextContent("OrksVousIA");
    expect(orks?.style.getPropertyValue("--faction")).toBe("var(--dow4-faction-orks)");
  });

  it("gives an unknown faction a readable name and the neutral colour", () => {
    render(<Badge kind="faction" faction={factionOf("dow4", "faction_7")} />);
    expect(screen.getByText("Faction 7").parentElement?.style.getPropertyValue("--faction")).toBe(
      "var(--faction-unknown)",
    );
  });
});

describe("Input and Select", () => {
  it("label their control and describe it with the hint", async () => {
    const onChange = vi.fn();
    render(
      <>
        <Input label="Server address" hint="Like http://host:17420" defaultValue="" />
        <Select
          label="Game"
          value="a"
          options={[
            { value: "a", label: "Alpha" },
            { value: "b", label: "Beta" },
          ]}
          onChange={onChange}
        />
      </>,
    );
    expect(screen.getByLabelText("Server address")).toHaveAccessibleDescription(
      "Like http://host:17420",
    );
    await userEvent.selectOptions(screen.getByLabelText("Game"), "b");
    expect(onChange).toHaveBeenCalledWith("b");
  });
});

describe("Toggle and Choice", () => {
  function Form() {
    const [on, setOn] = useState(false);
    const [pick, setPick] = useState<"a" | "b">("a");
    return (
      <>
        <Toggle label="Record" description="Saves video" checked={on} onChange={setOn} />
        {(["a", "b"] as const).map((id) => (
          <Choice
            key={id}
            name="pick"
            title={`Option ${id}`}
            description="Detail"
            checked={pick === id}
            onSelect={() => {
              setPick(id);
            }}
          />
        ))}
      </>
    );
  }

  it("switch with a click or the keyboard", async () => {
    render(<Form />);
    const toggle = screen.getByRole("switch", { name: /Record/ });
    expect(toggle).not.toBeChecked();
    await userEvent.click(screen.getByText("Saves video"));
    expect(toggle).toBeChecked();
    toggle.focus();
    await userEvent.keyboard(" ");
    expect(toggle).not.toBeChecked();

    await userEvent.click(screen.getByText("Option b"));
    expect(screen.getByRole("radio", { name: /Option b/ })).toBeChecked();
    expect(screen.getByRole("radio", { name: /Option a/ })).not.toBeChecked();
  });
});

describe("Tabs", () => {
  it("shows one panel and moves with the arrow keys", async () => {
    render(
      <Tabs
        label="Parts"
        tabs={[
          { id: "one", label: "One", panel: <p>First panel</p> },
          { id: "two", label: "Two", extra: 3, panel: <p>Second panel</p> },
          { id: "three", label: "Three", panel: <p>Third panel</p> },
        ]}
      />,
    );
    expect(screen.getByRole("tabpanel", { name: "One" })).toHaveTextContent("First panel");
    expect(screen.queryByText("Second panel")).toBeNull();

    await userEvent.click(screen.getByRole("tab", { name: "Two 3" }));
    expect(screen.getByRole("tabpanel")).toHaveTextContent("Second panel");

    await userEvent.keyboard("{ArrowRight}");
    expect(screen.getByRole("tab", { name: "Three" })).toHaveFocus();
    expect(screen.getByRole("tab", { name: "Three" })).toHaveAttribute("aria-selected", "true");
    await userEvent.keyboard("{ArrowRight}");
    expect(screen.getByRole("tab", { name: "One" })).toHaveFocus();
    await userEvent.keyboard("{End}");
    expect(screen.getByRole("tabpanel")).toHaveTextContent("Third panel");
  });
});

describe("Tooltip", () => {
  it("describes the element it wraps", () => {
    render(
      <Tooltip content="Player 76561198">
        <button type="button">Orks</button>
      </Tooltip>,
    );
    expect(screen.getByRole("button", { name: "Orks" })).toHaveAccessibleDescription(
      "Player 76561198",
    );
  });
});

describe("Toast", () => {
  afterEach(() => {
    vi.useRealTimers();
  });

  function Save() {
    const toast = useToast();
    return (
      <button
        type="button"
        onClick={() => {
          toast("Saved.");
        }}
      >
        Save
      </button>
    );
  }

  it("announces a message, then removes it on its own or on dismiss", async () => {
    render(
      <ToastProvider>
        <Save />
      </ToastProvider>,
    );
    expect(screen.queryByRole("status")).toBeNull();

    await userEvent.click(screen.getByRole("button", { name: "Save" }));
    expect(screen.getByRole("status")).toHaveTextContent("Saved.");
    await userEvent.click(screen.getByRole("button", { name: "Dismiss" }));
    expect(screen.queryByRole("status")).toBeNull();

    vi.useFakeTimers();
    act(() => {
      screen.getByRole("button", { name: "Save" }).click();
    });
    expect(screen.getByRole("status")).toHaveTextContent("Saved.");
    act(() => {
      vi.advanceTimersByTime(4000);
    });
    expect(screen.queryByRole("status")).toBeNull();
  });
});

describe("Skeleton, EmptyState and ErrorState", () => {
  it("hide skeletons from screen readers and name the loading region", () => {
    const { container } = render(
      <Loading>
        <Skeleton shape="row" />
      </Loading>,
    );
    expect(container.querySelector(".skeleton-row")).toHaveAttribute("aria-hidden", "true");
    expect(container.firstElementChild).toHaveAttribute("aria-busy", "true");
    expect(container.firstElementChild).toHaveAccessibleName("Loading");
  });

  it("title an empty view and alert on an error", () => {
    render(
      <>
        <EmptyState title="No matches yet" action={<Button>Refresh</Button>}>
          <p>Play one.</p>
        </EmptyState>
        <ErrorState>
          <p>storage error</p>
        </ErrorState>
      </>,
    );
    expect(screen.getByRole("heading", { name: "No matches yet" })).toBeVisible();
    expect(screen.getByRole("button", { name: "Refresh" })).toBeVisible();
    expect(screen.getByRole("alert")).toHaveTextContent("Something went wrongstorage error");
  });
});
