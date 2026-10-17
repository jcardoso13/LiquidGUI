//! Example documents shipped with the app: the welcome screen and the
//! "Import Example" menu entries.

pub struct Sample {
    pub name: &'static str,
    pub description: &'static str,
    pub template: &'static str,
    pub json: &'static str,
}

pub const WELCOME: Sample = Sample {
    name: "Welcome",
    description: "A guided tour of LiquidGUI",
    template: WELCOME_TEMPLATE,
    json: WELCOME_JSON,
};

pub const SAMPLES: &[Sample] = &[SAMPLE_CATALOG, SAMPLE_INVOICE];

const WELCOME_TEMPLATE: &str = r#"{%- comment -%}
  Welcome to LiquidGUI — a workbench for the Liquid template language.

  • "Input JSON"  holds the data model (an object; its keys become variables).
  • "Template"    is the Liquid source, rendered live by the LiquidRust engine.
  • "Output"      shows the rendered result — or a friendly error.

  Everything below is editable — the output refreshes as you type.
{%- endcomment -%}
{{ page.title | upcase }}
=========================================

Hello {{ customer.name | capitalize }}! You have {{ orders.size }} orders on file.

{% for order in orders %}
  {{ forloop.index }}) {{ order.id }}  [{{ order.status | upcase }}]
     {{ order.items.size }} items · {{ order.total | divided_by: 100.0 }} EUR · {{ order.date | date: "%b %d, %Y" }}
{% endfor %}

Spent in total: {{ orders | map: "total" | sum | divided_by: 100.0 }} EUR

{% if customer.vip %}
*** Loyalty tier: GOLD — thank you! ***
{% else %}
Standard tier — spend more to reach GOLD.
{% endif %}

Try it: edit the JSON, or write {% raw %}{{ "liquid" | upcase }}{% endraw %}
     -> {{ "liquid" | upcase }}
"#;

const WELCOME_JSON: &str = r#"{
  "page": {
    "title": "Account overview"
  },
  "customer": {
    "name": "ada",
    "email": "ada@example.com",
    "vip": true
  },
  "orders": [
    {
      "id": "A-1001",
      "status": "shipped",
      "total": 12500,
      "date": "2026-02-14",
      "items": [
        { "sku": "KB-01", "qty": 1 },
        { "sku": "MS-07", "qty": 2 }
      ]
    },
    {
      "id": "A-1002",
      "status": "pending",
      "total": 4990,
      "date": "2026-03-02",
      "items": [
        { "sku": "HS-22", "qty": 1 }
      ]
    },
    {
      "id": "A-1003",
      "status": "shipped",
      "total": 21900,
      "date": "2026-03-18",
      "items": [
        { "sku": "MN-32", "qty": 1 },
        { "sku": "KB-01", "qty": 1 },
        { "sku": "CP-11", "qty": 3 }
      ]
    }
  ]
}
"#;

const SAMPLE_CATALOG: Sample = Sample {
    name: "Product catalog",
    description: "Loops, sorting, filtering and table output",
    template: r#"{{ shop.name }}
{{ shop.tagline }}

CATALOG
{% assign featured = products | where: "featured" %}
Featured products: {{ featured.size }}

{% for product in products %}
  {{ forloop.index | plus: 100 }}. {{ product.name | upcase }}
      category : {{ product.category }}
      price    : {{ product.price }} {{ shop.currency }}
      stock    : {% if product.stock > 10 %}plenty{% elsif product.stock > 0 %}low ({{ product.stock }}){% else %}sold out{% endif %}
      {% unless product.shipping == "free" %}+ {{ product.shipping }} shipping{% endunless %}
{% endfor %}

PRICE LADDER
{% tablerow product in products | sort: "price" cols: 2 %}
  {{ product.name }} — {{ product.price }} {{ shop.currency }}
{% endtablerow %}

{% case shop.currency %}
  {% when "EUR" %}Prices include VAT.
  {% when "USD" %}Sales tax not included.
  {% else %}Currency {{ shop.currency }}
{% endcase %}

{% for product in products %}{% cycle "odd", "even" %}: {{ product.sku }}{% unless forloop.last %}, {% endunless %}{% endfor %}
"#,
    json: r#"{
  "shop": {
    "name": "Northwind Supplies",
    "tagline": "Everything for the modern desk",
    "currency": "EUR"
  },
  "products": [
    { "sku": "KB-01", "name": "mechanical keyboard", "category": "input", "price": 129.0, "stock": 42, "featured": true, "shipping": "free" },
    { "sku": "MS-07", "name": "ergonomic mouse", "category": "input", "price": 59.5, "stock": 8, "featured": true, "shipping": "4.90" },
    { "sku": "MN-32", "name": "27-inch monitor", "category": "display", "price": 329.0, "stock": 0, "featured": false, "shipping": "free" },
    { "sku": "HS-22", "name": "studio headphones", "category": "audio", "price": 89.0, "stock": 15, "featured": false, "shipping": "2.90" }
  ]
}
"#,
};

const SAMPLE_INVOICE: Sample = Sample {
    name: "Invoice",
    description: "Nested data, arithmetic and formatting",
    template: r#"{% assign subtotal = 0 %}
{% for line in invoice.lines %}
  {% assign line_total = line.qty | times: line.unit_price %}
  {% assign subtotal = subtotal | plus: line_total %}
{% endfor %}
{% assign vat = subtotal | times: invoice.vat_rate | divided_by: 100.0 %}
{% assign total = subtotal | plus: vat %}

INVOICE {{ invoice.number }}
Issued {{ invoice.issued | date: "%B %d, %Y" }} · due {{ invoice.due | date: "%b %d, %Y" }}

From: {{ invoice.from.name }}
      {{ invoice.from.address }}
To  : {{ invoice.to.name }} <{{ invoice.to.email }}>

{% for line in invoice.lines %}
  {{ line.description | truncate: 28 }}  {{ line.qty }} x {{ line.unit_price }}
  {% capture pad %}{{ line.qty | times: line.unit_price }}{% endcapture %}
                                    {{ pad }}
{% endfor %}

  --------------------------------------------
  Subtotal .. {{ subtotal }}
  VAT {{ invoice.vat_rate }}% .. {{ vat | round: 2 }}
  TOTAL ..... {{ total | round: 2 }} {{ invoice.currency }}

{% if invoice.paid %}
  Status: PAID — thank you!
{% else %}
  Status: OUTSTANDING — pay within {{ invoice.due_days }} days.
{% endif %}
"#,
    json: r#"{
  "invoice": {
    "number": "2026-0042",
    "issued": "2026-03-01",
    "due": "2026-03-31",
    "due_days": 30,
    "paid": false,
    "currency": "EUR",
    "vat_rate": 23,
    "from": { "name": "LiquidGUI Software Lda.", "address": "Rua do Templates 42, Porto" },
    "to": { "name": "Acme Corp", "email": "billing@acme.example" },
    "lines": [
      { "description": "Liquid template integration", "qty": 12, "unit_price": 95.0 },
      { "description": "Workshop: filters and tags", "qty": 2, "unit_price": 450.0 },
      { "description": "Support retainer (monthly)", "qty": 3, "unit_price": 300.0 }
    ]
  }
}
"#,
};
