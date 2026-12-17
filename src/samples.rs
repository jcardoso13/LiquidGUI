//! Example documents shipped with the app: the welcome screen and the
//! "Import Example" menu entries.

use crate::output_format::OutputFormat;

pub struct Sample {
    pub name: &'static str,
    pub description: &'static str,
    pub template: &'static str,
    pub json: &'static str,
    pub output_format: OutputFormat,
    pub needs_liquid_tag: bool,
    pub needs_extra_filters: bool,
}

pub const WELCOME: Sample = Sample {
    name: "Welcome",
    description: "A guided tour of LiquidGUI",
    template: WELCOME_TEMPLATE,
    json: WELCOME_JSON,
    output_format: OutputFormat::Txt,
    needs_liquid_tag: false,
    needs_extra_filters: false,
};

pub const SAMPLES: &[Sample] = &[SAMPLE_CATALOG, SAMPLE_INVOICE, SAMPLE_SALESFORCE];

const WELCOME_TEMPLATE: &str = r#"{%- comment -%}
  Welcome to LiquidGUI — a workbench for the Liquid template language.

  • "Input JSON"  holds the data model (an object; its keys become variables).
  • "Template"    is the Liquid source, rendered live by the Fluid-rs engine.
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
{% assign sorted_products = products | sort: "price" %}
{% tablerow product in sorted_products cols: 2 %}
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
    output_format: OutputFormat::Txt,
    needs_liquid_tag: false,
    needs_extra_filters: false,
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
    output_format: OutputFormat::Txt,
    needs_liquid_tag: false,
    needs_extra_filters: false,
};

const SAMPLE_SALESFORCE: Sample = Sample {
    name: "Salesforce (CloudLiquid)",
    description: "CloudLiquid {% liquid %} CRM transform with DataFilters",
    template: r##"{% comment %}
Hello, this is a comment!
This Liquid tries to show the full capabilities in CloudLiquid.
https://help.salesforce.com/s/articleView?id=sf.opportunities.htm&type=5 -> Opportunity Help Page
https://help.salesforce.com/s/articleView?id=sf.quotes_overview.htm&type=5 -> Quote Help Page
We are going to consider the following Input from a B2B scenario between a client and a CRM. We are using Salesforce as an example for this data transformation
{
    "OpportunityRequest":[
        {
            "Name":"TEST",
            "Description":"This is an example Opportunity",
            "Owner":"João Cardoso",
            "Quote":[
                {
                    "Name":"TEST QUOTE",
                    "Description":"This is an example Quote",
                    "QuoteLine":[
                        {
                            "Name": "TEST QUOTELINE",
                            "Description":"This is an example Quoteline"
                        }
                    ]
                }
            ]
        }
    ]
}
What is the goal? The Goal is to transform the following request to hit the Salesforce API. 
If the Opportunity is new and doesn't have Id, we are going to create a new Opportunity and we can nest all objects
If the Opportunity has an Id, we have to unnest the object and call each Salesforce Object Individually in an array format up to 200 records at a time.
Update Records in Salesforce API -> https://developer.salesforce.com/docs/atlas.en-us.api_rest.meta/api_rest/resources_composite_sobjects_collections_update.htm
This is an easier example than reality, in real use cases, before doing this transformation, we would also have lookups but we are going to ignore them in this Liquid!
Example Request to Update Records
{
   "allOrNone" : false,
   "records" : [{
      "attributes" : {"type" : "Account"},
      "id" : "001xx000003DGb2AAG",
      "NumberOfEmployees" : 27000
   },{
      "attributes" : {"type" : "Contact"},
      "id" : "003xx000004TmiQAAS",
      "Title" : "Lead Engineer"
   }]
}
Create Records in Tree using Salesforce API -> https://developer.salesforce.com/docs/atlas.en-us.api_rest.meta/api_rest/resources_composite_sobject_tree.htm
{
"records" :[{
    "attributes" : {"type" : "Account", "referenceId" : "ref1"},
    "name" : "SampleAccount",
    "phone" : "1234567890",
    "website" : "www.salesforce.com",
    "numberOfEmployees" : "100",
    "industry" : "Banking",
    "Contacts" : {
      "records" : [{
         "attributes" : {"type" : "Contact", "referenceId" : "ref2"},
         "lastname" : "Smith",
         "title" : "President",
         "email" : "sample@salesforce.com"
         },{         
         "attributes" : {"type" : "Contact", "referenceId" : "ref3"},
         "lastname" : "Evans",
         "title" : "Vice President",
         "email" : "sample@salesforce.com"
         }]
      }
    },{
    "attributes" : {"type" : "Account", "referenceId" : "ref4"},
    "name" : "SampleAccount2",
    "phone" : "1234567890",
    "website" : "www.salesforce2.com",
    "numberOfEmployees" : "100",
    "industry" : "Banking"
     }]
}

So the Output goal is the following
{
    "CreateOpportunity":{
            "records" :[{
                "attributes" : {"type" : "Account", "referenceId" : "ref1"},
                "name" : "SampleAccount",
                "phone" : "1234567890",
                "website" : "www.salesforce.com",
                "numberOfEmployees" : "100",
                "industry" : "Banking",
                "Contacts" : {
                "records" : [{
                    "attributes" : {"type" : "Contact", "referenceId" : "ref2"},
                    "lastname" : "Smith",
                    "title" : "President",
                    "email" : "sample@salesforce.com"
                    },{         
                    "attributes" : {"type" : "Contact", "referenceId" : "ref3"},
                    "lastname" : "Evans",
                    "title" : "Vice President",
                    "email" : "sample@salesforce.com"
                    }]
                }
                },{
                "attributes" : {"type" : "Account", "referenceId" : "ref4"},
                "name" : "SampleAccount2",
                "phone" : "1234567890",
                "website" : "www.salesforce2.com",
                "numberOfEmployees" : "100",
                "industry" : "Banking"
                }]
        },
            "UpdateOpportunity":{
                "allOrNone" : false,
                "records" : [{
                    "attributes" : {"type" : "Account"},
                    "id" : "001xx000003DGb2AAG",
                    "NumberOfEmployees" : 27000
                },{
                    "attributes" : {"type" : "Contact"},
                    "id" : "003xx000004TmiQAAS",
                    "Title" : "Lead Engineer"
                }]
    }
}
{%endcomment%}
{% liquid
     assign CreateOpportunity = null | create_list 
     assign UpdateOpportunity = null | create_list
     assign quotelinetype = "QuoteLine" | create_object : "type"
     assign quotetype = "Quote" | create_object : "type" 
     assign opportunitytype = "Opportunity" | create_object : "type"  
     for item in content.OpportunityRequest 
          if item.Id != null 
             for quote in item.Quote 
                 for quoteline in quote.QuoteLine 
                        assign line = quoteline | add_property : "attributes", quotelinetype
                        assign UpdateOpportunity = UpdateOpportunity | add_to_list: line
                 endfor 
                 assign quo = quote | remove_property : "QuoteLine" 
                 assign line = quo | add_property : "attributes", quotetype
                 assign UpdateOpportunity = UpdateOpportunity | add_to_list: line 
             endfor 
             assign opp = item | remove_property: "Quote"
             assign line = opp | add_property : "attributes", opportunitytype 
             assign UpdateOpportunity = UpdateOpportunity | add_to_list: line 
          else 
            assign CreateOpportunity = CreateOpportunity | add_to_list: item 
         endif 
     endfor 
%}
{
    "CreateOpportunity":{
        "records": {{CreateOpportunity | json }}
    },
    "UpdateOpportunity":{
        "allOrNone" : false,
        "records": {{UpdateOpportunity | json }}
    }
}
"##,
    json: r##"{
    "OpportunityRequest":[
        {
            "Name":"TEST",
            "Description":"This is an example Opportunity",
            "Owner":"João Cardoso",
            "Quote":[
                {
                    "Name":"TEST QUOTE",
                    "Description":"This is an example Quote",
                    "Property1": null,
                    "QuoteLine":[
                        {
                            "Name": "TEST QUOTELINE",
                            "Description":"This is an example Quoteline"
                        }
                    ]
                }
            ]
        },
        {
            "Name":"TEST",
            "Id":"TEST",
            "Description":"This is an example Opportunity",
            "Owner":"João Cardoso",
            "Quote":[
                {
                    "Name":"TEST QUOTE",
                    "Description":"This is an example Quote",
                    "QuoteLine":[
                        {
                            "Name": "TEST QUOTELINE",
                            "Description":"This is an example Quoteline"
                        }
                    ]
                }
            ]
        }
    ]
}
"##,
    output_format: OutputFormat::Json,
    needs_liquid_tag: true,
    needs_extra_filters: true,
};
