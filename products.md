export const CATEGORIES = [
  'Solar Panels & Lighting',
  'Solar Lights',
  'Solar Street Lights',
  'Solar Flood Lights',
  'Batteries & Energy Storage',
  'Commercial & Industrial Solar',
  'Complete Solar Systems & Kits',
  'Inverters, Chargers & MPPTs',
  'Monitoring & Communication Accessories',
] as const;

export type Category = (typeof CATEGORIES)[number];

export interface Product {
  id: string;
  slug: string;
  name: string;
  brand: string;
  category: Category;
  price: number | null;
  oldPrice?: number | null;
  stock?: {
    status: 'in_stock' | 'out_of_stock' | 'pre_order';
    quantity?: number;
  };
  sku?: string;
  summary: string;
  description: string;
  features?: string[];
  specs: [string, string][];
  images: string[];
  warranty?: string;
  support?: string;
  installation?: string[];
  applications?: string[];
  paymentOptions?: {
    name: string;
    description: string;
    payments?: number;
    amountPerPayment?: number;
  }[];

  featured?: boolean;
}

export const PRODUCTS: Product[] = [
  {
    id: 'blue-carbon-56w-solar-king-2',
    slug: 'blue-carbon-56w-solar-king-2',
    name: 'Blue Carbon 56W 5,800-Lumen LED Solar Street Light, Solar King Light 2.0',
    brand: 'Blue Carbon',
    category: 'Solar Street Lights',
    price: null,
    oldPrice: null,
    sku: '45515',
    stock: {
      status: 'in_stock',
    },

    featured: true,

    summary:
      '56W CREE LED solar street light with 5,800 lumens, 120W monocrystalline solar panel, 90Ah LiFePO₄ battery and intelligent dusk-to-dawn lighting.',

    description:
      'The Blue Carbon Solar King Light 2.0 is an integrated solar street light designed for roads, compounds, residential areas, parks and rural pathways. It combines a high-output CREE LED, Grade A+ monocrystalline solar panel and high-cycle LiFePO₄ battery with intelligent dusk-to-dawn power management.',

    features: [
      '56W CREE LEDs delivering 5,800 lumens',
      '120W Grade A+ monocrystalline solar panel',
      '90 ± 5Ah LiFePO₄ battery',
      'Automatic dusk-to-dawn operation',
      '6 + X intelligent all-night lighting mode',
      'At least 12 hours of lighting duration',
      'Remote control for lighting modes and brightness',
      '6-hour and 8-hour timer options',
      '85% and 70% dimming modes',
      'IP65 dust and water resistance',
      'Patented one-piece aluminium-magnesium alloy body',
      'UV-resistant PC optical lens',
      'High-cycle LiFePO₄ battery chemistry',
      'Designed for extreme climate conditions',
      'Pre-assembled modular design for faster installation',
      'Fits standard 60mm spigot poles',
    ],

    specs: [
      ['LED Power', '56 W'],
      ['Light Output', '5,800 lumens'],
      ['LED Type', 'CREE LEDs'],
      ['Solar Panel', '5 V / 120 W Grade A+ monocrystalline PV'],
      ['Battery', '3.2 V / 90 ± 5 Ah LiFePO₄'],
      ['Colour Temperature', '3,000 – 6,500 K'],
      ['Lighting Duration', '≥ 12 hours in 6 + X intelligent mode'],
      ['Recommended Mounting Height', '8 – 10 m'],
      ['Optimal Pole Spacing', '35 – 45 m'],
      ['Full-Sun Charging Time', '3 – 4 hours'],
      ['Operating Temperature', '–47 °C to +70 °C'],
      ['Storage Temperature', '0 °C to +55 °C'],
      ['Relative Humidity', '≤ 90% RH'],
      ['Ingress Protection', 'IP65'],
      ['Warranty', '12 months'],
      ['Product Life', 'Over 10 years'],
      ['Packaged LED Unit Dimensions', '650 × 320 × 325 mm'],
      ['Mounting', 'Standard 60 mm spigot pole'],
    ],

    applications: [
      'Roads',
      'Residential roads',
      'Compounds',
      'Parks',
      'Squares',
      'Private gardens',
      'Rural pathways',
    ],

    installation: [
      'Mounts on standard 60 mm spigot poles',
      'Recommended mounting height: 8 – 10 m',
      'Recommended pole spacing: 35 – 45 m',
      'Integrated pre-assembled lamp head and battery module',
    ],
    warranty: '12 Months Warranty',
    support: 'Lifetime After-Sales Support',
    paymentOptions: [
      {
        name: 'DC Power UG Smart Instalments – 6 payments',
        description:
          'Apply today. Get approved. Pay consistently. Receive after 4 instalments. Clear balance slowly.',
        payments: 6,
      },
      {
        name: 'DC Power UG Smart Instalments – 10 payments',
        description:
          'Apply today. Get approved. Pay consistently. Receive after 7 instalments. Clear balance slowly.',
        payments: 10,
      },
      {
        name: 'DC Power UG Save',
        description:
          'Request today. Save gradually. Complete payment and receive after full payment.',
      },
    ],

    images: [
      '/images/products/Blue Carbon 56W 5,800-Lumen LED Solar Street Light, Solar King Light 2.0.jpg',
      '/images/products/Blue Carbon 56W 5,800-Lumen LED Solar Street Light, Solar King Light 2.0-1.jpg',
    ],
  },
  {
    id: 'blue-carbon-wawa-light-6',
    slug: 'blue-carbon-wawa-light-6',
    name: 'Blue Carbon WaWa Light 6.0 Solar Flood Light BCT-WW6.0, 5,600 Lumens',
    brand: 'Blue Carbon',
    category: 'Solar Flood Lights',
    price: null,
    oldPrice: null,
    sku: '44809',
    stock: {
      status: 'in_stock',
    },
    featured: true,
    summary:
      '5,600-lumen solar flood light with a 105W monocrystalline solar panel, 80Ah LiFePO₄ battery and remote-controlled intelligent power management.',
    description:
      'The Blue Carbon WaWa Light 6.0 is a high-output solar flood light designed for outdoor commercial, security and public-space lighting. It uses a 105W monocrystalline solar panel, 80Ah LiFePO₄ battery and intelligent 6 + X power control for extended night operation.',
    features: [
      '5,600 lumens light output',
      '105W monocrystalline solar panel',
      '3.2V / 80Ah LiFePO₄ lithium battery',
      'Automatic solar charging',
      '6 + X intelligent power control',
      '6-hour and 8-hour timing modes',
      'Remote control for on/off and brightness',
      'Remote-controlled working modes',
      '100,000-hour LED lifespan',
      'Imported high-lumen LED beads',
      'Aluminium-magnesium alloy casing',
      'PC outdoor optical lens',
      'No grid wiring required',
      'Multiple installation options',
      'IP-rated outdoor construction',
    ],
    specs: [
      ['Product Name', 'WaWa Light 6.0'],
      ['Model', 'BCT-WW6.0'],
      ['Product Type', 'Solar flood light'],
      ['Brand', 'Blue Carbon'],
      ['Light Output', '5,600 lumens'],
      ['Solar Panel', '5 V / 105 W monocrystalline'],
      ['Lighting Mode', '6 + X intelligent power control'],
      ['Remote Control', 'Yes'],
      ['Timing Modes', '6-hour and 8-hour'],
      ['LED Lifespan', '100,000 hours'],
      ['Battery Type', 'LiFePO₄ lithium battery'],
      ['Battery Rating', '3.2 V / 80 Ah'],
      ['Charging Method', 'Solar charging'],
      ['Grid Electricity', 'Not required'],
      ['Housing Material', 'Aluminium-magnesium alloy'],
      ['Lens Type', 'PC outdoor optical lens'],
      ['Outdoor Use', 'Yes'],
      ['Working Temperature', '-40 °C to +70 °C'],
      ['Wiring', 'No grid wiring required for normal solar operation'],
      ['Warranty', '12 months'],
    ],
    applications: [
      'Streets',
      'Parks',
      'Hotels',
      'Factories',
      'Basketball courts',
      'Commercial spaces',
      'Security lighting',
      'Outdoor public spaces',
    ],
    installation: [
      'Ground installation',
      'Pole installation',
      'Billboard installation',
      'Lamp post installation',
      'Wall installation',
    ],
    warranty: '12 Months Warranty',
    support: 'Lifetime After-Sales Support',
    paymentOptions: [
      {
        name: 'DC Power UG Smart Instalments – 6 payments',
        description:
          'Apply today. Get approved. Pay consistently. Receive after 4 instalments. Clear balance slowly.',
        payments: 6,
      },
      {
        name: 'DC Power UG Smart Instalments – 10 payments',
        description:
          'Apply today. Get approved. Pay consistently. Receive after 7 instalments. Clear balance slowly.',
        payments: 10,
      },
      {
        name: 'DC Power UG Save',
        description:
          'Request today. Save gradually. Complete payment and receive after full payment.',
      },
    ],
    images: [
      '/images/products/blue-carbon-wawa-light-6-0-solar-flood-light-bct-ww6-0-2.webp',
      '/images/products/blue-carbon-wawa-light-6-0-solar-flood-light-bct-ww6-0.webp',
    ],
  },
];
