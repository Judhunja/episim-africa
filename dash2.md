<!DOCTYPE html>
<html lang="en">
  <head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>Kenya Disease Simulation Platform</title>
    <script src="https://cdn.tailwindcss.com"></script>
    <script src="https://unpkg.com/leaflet@1.7.1/dist/leaflet.js"></script>
    <script src="https://cdn.jsdelivr.net/npm/@turf/turf@6/turf.min.js"></script>
    <link
      rel="stylesheet"
      href="https://unpkg.com/leaflet@1.7.1/dist/leaflet.css"
    />
    <style>
      #map {
        height: 600px;
        width: 100%;
        border-radius: 0.5rem;
        margin-bottom: 1rem;
      }
      .slider-container {
        width: 100%;
        margin-bottom: 1rem;
      }
      .slider-label {
        display: flex;
        justify-content: space-between;
        margin-bottom: 0.25rem;
      }
      input[type="range"] {
        width: 100%;
      }
      .legend {
        padding: 0.5rem;
        background: white;
        border-radius: 0.5rem;
        box-shadow: 0 1px 3px 0 rgba(0, 0, 0, 0.1),
          0 1px 2px 0 rgba(0, 0, 0, 0.06);
      }
      .legend-item {
        display: flex;
        align-items: center;
        margin-bottom: 0.25rem;
      }
      .legend-color {
        width: 20px;
        height: 20px;
        margin-right: 0.5rem;
        border-radius: 0.25rem;
      }
      .tooltip {
        position: absolute;
        padding: 0.5rem;
        background: rgba(255, 255, 255, 0.9);
        border-radius: 0.25rem;
        pointer-events: none;
        font-size: 0.8rem;
        z-index: 1000;
        box-shadow: 0 1px 3px 0 rgba(0, 0, 0, 0.1),
          0 1px 2px 0 rgba(0, 0, 0, 0.06);
      }
      .parameter-section {
        background: #f8fafc;
        border: 1px solid #e2e8f0;
        border-radius: 0.5rem;
        padding: 1rem;
        margin-bottom: 1rem;
      }
    </style>
  </head>
  <body class="bg-gray-100">
    <div class="container mx-auto px-4 py-8">
      <div class="bg-white rounded-lg shadow-lg p-6 mb-8">
        <h1 class="text-3xl font-bold text-gray-800 mb-2">
          Kenya Disease Simulation Platform
        </h1>
        <p class="text-gray-600 mb-4">
          A comprehensive agent-based model for simulating disease spread in
          Kenya. Customize disease characteristics, transmission modes, genetic
          factors, and interventions to model any infectious disease with
          realistic population distribution based on 2019 census data.
        </p>

        <!-- Parameters Section -->
        <div class="mb-8">
          <h2 class="text-xl font-semibold text-gray-700 mb-4">
            Simulation Parameters
          </h2>
          <div
            class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 xl:grid-cols-5 gap-6"
          >
            <!-- Basic Simulation Parameters -->
            <div class="parameter-section">
              <h3 class="text-lg font-semibold text-gray-700 mb-3">
                Basic Parameters
              </h3>
              <div class="mb-4">
                <div class="flex justify-between items-center mb-2">
                  <label
                    for="populationSize"
                    class="text-sm font-medium text-gray-700"
                    >Population Size</label
                  >
                  <span id="populationSizeValue" class="text-sm text-gray-500"
                    >2000</span
                  >
                </div>
                <input
                  type="range"
                  id="populationSize"
                  min="100"
                  max="10000"
                  value="2000"
                  step="100"
                  class="w-full h-2 bg-gray-200 rounded-lg appearance-none cursor-pointer"
                />
              </div>
              <div class="mb-4">
                <div class="flex justify-between items-center mb-2">
                  <label
                    for="initialInfected"
                    class="text-sm font-medium text-gray-700"
                    >Initial Infected</label
                  >
                  <span id="initialInfectedValue" class="text-sm text-gray-500"
                    >10</span
                  >
                </div>
                <input
                  type="range"
                  id="initialInfected"
                  min="1"
                  max="200"
                  value="10"
                  class="w-full h-2 bg-gray-200 rounded-lg appearance-none cursor-pointer"
                />
              </div>
              <div class="mb-4">
                <div class="flex justify-between items-center mb-2">
                  <label
                    for="mobility"
                    class="text-sm font-medium text-gray-700"
                    >Population Mobility</label
                  >
                  <span id="mobilityValue" class="text-sm text-gray-500"
                    >0.5</span
                  >
                </div>
                <input
                  type="range"
                  id="mobility"
                  min="0.1"
                  max="1"
                  value="0.5"
                  step="0.1"
                  class="w-full h-2 bg-gray-200 rounded-lg appearance-none cursor-pointer"
                />
              </div>
            </div>

            <!-- Disease Characteristics -->
            <div class="parameter-section">
              <h3 class="text-lg font-semibold text-gray-700 mb-3">
                Disease Characteristics
              </h3>
              <div class="mb-4">
                <div class="flex justify-between items-center mb-2">
                  <label
                    for="transmissionRate"
                    class="text-sm font-medium text-gray-700"
                    >Base Transmission Rate</label
                  >
                  <span id="transmissionRateValue" class="text-sm text-gray-500"
                    >0.3</span
                  >
                </div>
                <input
                  type="range"
                  id="transmissionRate"
                  min="0.01"
                  max="0.9"
                  value="0.3"
                  step="0.01"
                  class="w-full h-2 bg-gray-200 rounded-lg appearance-none cursor-pointer"
                />
              </div>
              <div class="mb-4">
                <div class="flex justify-between items-center mb-2">
                  <label
                    for="incubationPeriod"
                    class="text-sm font-medium text-gray-700"
                    >Incubation Period (days)</label
                  >
                  <span id="incubationPeriodValue" class="text-sm text-gray-500"
                    >5</span
                  >
                </div>
                <input
                  type="range"
                  id="incubationPeriod"
                  min="1"
                  max="30"
                  value="5"
                  class="w-full h-2 bg-gray-200 rounded-lg appearance-none cursor-pointer"
                />
              </div>
              <div class="mb-4">
                <div class="flex justify-between items-center mb-2">
                  <label
                    for="infectiousPeriod"
                    class="text-sm font-medium text-gray-700"
                    >Infectious Period (days)</label
                  >
                  <span id="infectiousPeriodValue" class="text-sm text-gray-500"
                    >10</span
                  >
                </div>
                <input
                  type="range"
                  id="infectiousPeriod"
                  min="1"
                  max="30"
                  value="10"
                  class="w-full h-2 bg-gray-200 rounded-lg appearance-none cursor-pointer"
                />
              </div>
              <div class="mb-4">
                <div class="flex justify-between items-center mb-2">
                  <label
                    for="recoveryTime"
                    class="text-sm font-medium text-gray-700"
                    >Recovery Time (days)</label
                  >
                  <span id="recoveryTimeValue" class="text-sm text-gray-500"
                    >14</span
                  >
                </div>
                <input
                  type="range"
                  id="recoveryTime"
                  min="3"
                  max="60"
                  value="14"
                  class="w-full h-2 bg-gray-200 rounded-lg appearance-none cursor-pointer"
                />
              </div>
              <div class="mb-4">
                <div class="flex justify-between items-center mb-2">
                  <label
                    for="baseFatalityRate"
                    class="text-sm font-medium text-gray-700"
                    >Base Fatality Rate (%)</label
                  >
                  <span id="baseFatalityRateValue" class="text-sm text-gray-500"
                    >2.0</span
                  >
                </div>
                <input
                  type="range"
                  id="baseFatalityRate"
                  min="0.1"
                  max="50"
                  value="2.0"
                  step="0.1"
                  class="w-full h-2 bg-gray-200 rounded-lg appearance-none cursor-pointer"
                />
              </div>
            </div>

            <!-- Transmission Modes -->
            <div class="parameter-section">
              <h3 class="text-lg font-semibold text-gray-700 mb-3">
                Transmission Modes
              </h3>
              <div class="space-y-3">
                <div class="flex items-center">
                  <input
                    type="checkbox"
                    id="airborneTransmission"
                    checked
                    class="h-4 w-4 text-blue-600 focus:ring-blue-500 border-gray-300 rounded"
                  />
                  <label
                    for="airborneTransmission"
                    class="ml-2 text-sm text-gray-700"
                    >Airborne/Respiratory</label
                  >
                </div>
                <div class="flex items-center">
                  <input
                    type="checkbox"
                    id="contactTransmission"
                    class="h-4 w-4 text-blue-600 focus:ring-blue-500 border-gray-300 rounded"
                  />
                  <label
                    for="contactTransmission"
                    class="ml-2 text-sm text-gray-700"
                    >Direct Contact</label
                  >
                </div>
                <div class="flex items-center">
                  <input
                    type="checkbox"
                    id="vectorTransmission"
                    class="h-4 w-4 text-blue-600 focus:ring-blue-500 border-gray-300 rounded"
                  />
                  <label
                    for="vectorTransmission"
                    class="ml-2 text-sm text-gray-700"
                    >Vector-borne</label
                  >
                </div>
                <div class="flex items-center">
                  <input
                    type="checkbox"
                    id="waterborneTransmission"
                    class="h-4 w-4 text-blue-600 focus:ring-blue-500 border-gray-300 rounded"
                  />
                  <label
                    for="waterborneTransmission"
                    class="ml-2 text-sm text-gray-700"
                    >Waterborne</label
                  >
                </div>
                <div class="flex items-center">
                  <input
                    type="checkbox"
                    id="sexualTransmission"
                    class="h-4 w-4 text-blue-600 focus:ring-blue-500 border-gray-300 rounded"
                  />
                  <label
                    for="sexualTransmission"
                    class="ml-2 text-sm text-gray-700"
                    >Sexual</label
                  >
                </div>
              </div>
            </div>

            <!-- Genetic and Environmental Factors -->
            <div class="parameter-section">
              <h3 class="text-lg font-semibold text-gray-700 mb-3">
                Genetic & Environmental Factors
              </h3>
              <div class="mb-4">
                <div class="flex justify-between items-center mb-2">
                  <label
                    for="geneticSusceptibility"
                    class="text-sm font-medium text-gray-700"
                    >Genetic Susceptibility Variation</label
                  >
                  <span
                    id="geneticSusceptibilityValue"
                    class="text-sm text-gray-500"
                    >0.2</span
                  >
                </div>
                <input
                  type="range"
                  id="geneticSusceptibility"
                  min="0"
                  max="1"
                  value="0.2"
                  step="0.05"
                  class="w-full h-2 bg-gray-200 rounded-lg appearance-none cursor-pointer"
                />
              </div>
              <div class="mb-4">
                <div class="flex justify-between items-center mb-2">
                  <label
                    for="environmentalFactor"
                    class="text-sm font-medium text-gray-700"
                    >Environmental Impact</label
                  >
                  <span
                    id="environmentalFactorValue"
                    class="text-sm text-gray-500"
                    >0.1</span
                  >
                </div>
                <input
                  type="range"
                  id="environmentalFactor"
                  min="0"
                  max="1"
                  value="0.1"
                  step="0.05"
                  class="w-full h-2 bg-gray-200 rounded-lg appearance-none cursor-pointer"
                />
              </div>
              <div class="mb-4">
                <div class="flex justify-between items-center mb-2">
                  <label
                    for="seasonalVariation"
                    class="text-sm font-medium text-gray-700"
                    >Seasonal Variation</label
                  >
                  <span
                    id="seasonalVariationValue"
                    class="text-sm text-gray-500"
                    >0.3</span
                  >
                </div>
                <input
                  type="range"
                  id="seasonalVariation"
                  min="0"
                  max="1"
                  value="0.3"
                  step="0.1"
                  class="w-full h-2 bg-gray-200 rounded-lg appearance-none cursor-pointer"
                />
              </div>
            </div>

            <!-- Intervention Strategies -->
            <div class="parameter-section">
              <h3 class="text-lg font-semibold text-gray-700 mb-3">
                Intervention Strategies
              </h3>
              <div class="space-y-3">
                <div class="flex items-center">
                  <input
                    type="checkbox"
                    id="socialDistancing"
                    class="h-4 w-4 text-blue-600 focus:ring-blue-500 border-gray-300 rounded"
                  />
                  <label
                    for="socialDistancing"
                    class="ml-2 text-sm text-gray-700"
                    >Social Distancing</label
                  >
                </div>
                <div class="flex items-center">
                  <input
                    type="checkbox"
                    id="maskWearing"
                    class="h-4 w-4 text-blue-600 focus:ring-blue-500 border-gray-300 rounded"
                  />
                  <label for="maskWearing" class="ml-2 text-sm text-gray-700"
                    >Protective Equipment</label
                  >
                </div>
                <div class="flex items-center">
                  <input
                    type="checkbox"
                    id="lockdown"
                    class="h-4 w-4 text-blue-600 focus:ring-blue-500 border-gray-300 rounded"
                  />
                  <label for="lockdown" class="ml-2 text-sm text-gray-700"
                    >Movement Restrictions</label
                  >
                </div>
                <div class="flex items-center">
                  <input
                    type="checkbox"
                    id="vaccination"
                    class="h-4 w-4 text-blue-600 focus:ring-blue-500 border-gray-300 rounded"
                  />
                  <label for="vaccination" class="ml-2 text-sm text-gray-700"
                    >Vaccination/Prophylaxis</label
                  >
                </div>
                <div class="flex items-center">
                  <input
                    type="checkbox"
                    id="quarantine"
                    class="h-4 w-4 text-blue-600 focus:ring-blue-500 border-gray-300 rounded"
                  />
                  <label for="quarantine" class="ml-2 text-sm text-gray-700"
                    >Quarantine</label
                  >
                </div>
              </div>
            </div>
          </div>

          <!-- Control Buttons -->
          <div class="flex justify-center space-x-4 mt-6">
            <button
              id="startBtn"
              class="bg-blue-600 hover:bg-blue-700 text-white py-2 px-6 rounded-md transition duration-300"
            >
              Start Simulation
            </button>
            <button
              id="pauseBtn"
              class="bg-yellow-500 hover:bg-yellow-600 text-white py-2 px-6 rounded-md transition duration-300"
            >
              Pause
            </button>
            <button
              id="resetBtn"
              class="bg-red-600 hover:bg-red-700 text-white py-2 px-6 rounded-md transition duration-300"
            >
              Reset
            </button>
          </div>
        </div>

        <!-- Map Section -->
        <div class="mb-8">
          <h2 class="text-xl font-semibold text-gray-700 mb-4">
            Simulation Map
          </h2>
          <div id="map"></div>
          <div id="tooltip" class="tooltip" style="display: none"></div>
        </div>

        <div class="mt-8 grid grid-cols-1 md:grid-cols-2 lg:grid-cols-5 gap-4">
          <div class="bg-white p-4 rounded-lg shadow">
            <h3 class="text-sm font-medium text-gray-500">Total Population</h3>
            <p
              id="totalPopulation"
              class="text-2xl font-semibold text-gray-800"
            >
              5000
            </p>
          </div>
          <div class="bg-white p-4 rounded-lg shadow">
            <h3 class="text-sm font-medium text-gray-500">Susceptible</h3>
            <p
              id="susceptibleCount"
              class="text-2xl font-semibold text-blue-600"
            >
              4950
            </p>
          </div>
          <div class="bg-white p-4 rounded-lg shadow">
            <h3 class="text-sm font-medium text-gray-500">Infected</h3>
            <p id="infectedCount" class="text-2xl font-semibold text-red-600">
              50
            </p>
          </div>
          <div class="bg-white p-4 rounded-lg shadow">
            <h3 class="text-sm font-medium text-gray-500">Recovered</h3>
            <p
              id="recoveredCount"
              class="text-2xl font-semibold text-green-600"
            >
              0
            </p>
          </div>
          <div class="bg-white p-4 rounded-lg shadow">
            <h3 class="text-sm font-medium text-gray-500">Deceased</h3>
            <p id="deceasedCount" class="text-2xl font-semibold text-gray-900">
              0
            </p>
          </div>
        </div>

        <div class="mt-8">
          <h2 class="text-xl font-semibold text-gray-700 mb-4">
            Transmission Graph
          </h2>
          <div class="bg-white p-4 rounded-lg shadow">
            <canvas id="transmissionChart" height="200"></canvas>
          </div>
        </div>

        <div class="mt-8">
          <div class="legend bg-white p-4 rounded-lg shadow">
            <h3 class="text-sm font-medium text-gray-700 mb-2">Legend</h3>
            <div class="legend-item">
              <div class="legend-color bg-blue-500"></div>
              <span class="text-sm">Susceptible</span>
            </div>
            <div class="legend-item">
              <div class="legend-color bg-red-500"></div>
              <span class="text-sm">Infected</span>
            </div>
            <div class="legend-item">
              <div class="legend-color bg-green-500"></div>
              <span class="text-sm">Recovered</span>
            </div>
            <div class="legend-item">
              <div class="legend-color bg-yellow-500"></div>
              <span class="text-sm">Vaccinated</span>
            </div>
            <div class="legend-item">
              <div class="legend-color bg-gray-900"></div>
              <span class="text-sm">Deceased</span>
            </div>

            <div class="legend-item">
              <img
                src="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='%23FF9800'%3E%3Cpath d='M10 20v-6h4v6h5v-8h3L12 3 2 12h3v8z'/%3E%3C/svg%3E"
                class="legend-color"
                style="border-radius: 0"
              />
              <span class="text-sm">Household</span>
            </div>
          </div>
        </div>
      </div>
    </div>

    <script src="https://cdn.jsdelivr.net/npm/chart.js"></script>
    <script src="https://unpkg.com/osmtogeojson@3.0.0-beta.4/osmtogeojson.js"></script>
    <script type="module">
      // Kenya population demographics (2019 census)
      const KENYA_DEMOGRAPHICS = {
        ageDistribution: [
          { min: 0, max: 4, percent: 14.3 },
          { min: 5, max: 9, percent: 13.1 },
          { min: 10, max: 14, percent: 12.1 },
          { min: 15, max: 19, percent: 10.6 },
          { min: 20, max: 24, percent: 9.1 },
          { min: 25, max: 29, percent: 7.9 },
          { min: 30, max: 34, percent: 6.7 },
          { min: 35, max: 39, percent: 5.7 },
          { min: 40, max: 44, percent: 4.7 },
          { min: 45, max: 49, percent: 3.8 },
          { min: 50, max: 54, percent: 3.1 },
          { min: 55, max: 59, percent: 2.4 },
          { min: 60, max: 64, percent: 1.9 },
          { min: 65, max: 69, percent: 1.4 },
          { min: 70, max: 74, percent: 1.0 },
          { min: 75, max: 79, percent: 0.7 },
          { min: 80, max: 84, percent: 0.4 },
          { min: 85, max: 89, percent: 0.2 },
          { min: 90, max: 94, percent: 0.1 },
          { min: 95, max: 99, percent: 0.1 },
          { min: 100, max: 104, percent: 0.0 },
        ],
        urbanRuralSplit: { urban: 27.8, rural: 72.2 },
        householdSize: 3.9,

        comorbidities: {
          hypertension: 24.5,
          diabetes: 2.4,
          hiv: 4.8,
          tuberculosis: 0.5,
        },
      };

      // Kenyan counties with 2019 census population and coordinates
      const SUB_COUNTIES = [{ name: "" }];

      const constituencies = [
        "Ainabkoi",
        "Ainamoi",
        "Aldai",
        "Alego Usonga",
        "Awendo",
        "Bahati",
        "Balambala",
        "Banissa",
        "Baringo Central",
        "Baringo North",
        "Baringo South",
        "Belgut",
        "Bobasi",
        "Bomachoge Borabu",
        "Bomachoge Chache",
        "Bomet Central",
        "Bomet East",
        "Bonchari",
        "Bondo",
        "Borabu",
        "Budalangi",
        "Bumula",
        "Bura",
        "Buret",
        "Butere",
        "Butula",
        "Buuri",
        "Cental Imenti",
        "Changamwe",
        "Chepalungu",
        "Cherangany",
        "Chesumei",
        "Dadaab",
        "Dagoretti",
        "Dujis",
        "Eldama Ravine",
        "Eldas",
        "Embakasi Central",
        "Embakasi East",
        "Embakasi North",
        "Embakasi South",
        "Embakasi West",
        "Emgwen",
        "Emuhaya",
        "Emurua Dikirr",
        "Endebess",
        "Fafi",
        "Funyula",
        "Gachoka",
        "Galole",
        "Ganze",
        "Garsen",
        "Gatanga",
        "Gatundu North",
        "Gatundu South",
        "Gem",
        "Gichugu",
        "Gilgil",
        "Githunguri",
        "Hamisi",
        "Homa Bay",
        "Igembe Central",
        "Igembe North",
        "Igembe South",
        "Ijara",
        "Ikolomani",
        "Isiolo North",
        "Isiolo South",
        "Jomvu",
        "Juja",
        "Kabete",
        "Kabondo Kasipul",
        "Kabuchai",
        "Kacheliba",
        "Kaiti",
        "Kajiado Central",
        "Kajiado East",
        "Kajiado North",
        "Kajiado South",
        "Kajiado West",
        "Kaloleni",
        "Kamukunji",
        "Kandara",
        "Kanduyi",
        "Kangema",
        "Kangundo",
        "Kapenguria",
        "Kapseret",
        "Karachuonyo",
        "Kasarani",
        "Kasipul",
        "Kathiani",
        "Keiyo North",
        "Keiyo South",
        "Kesses",
        "Khwisero",
        "Kiambaa",
        "Kiambu",
        "Kibra",
        "Kibwezi East",
        "Kibwezi West",
        "Kieni",
        "Kigumo",
        "Kiharu",
        "Kikuyu",
        "Kilgoris",
        "Kilifi North",
        "Kilifi South",
        "Kilimani",
        "Kilome",
        "Kimilili",
        "Kiminini",
        "Kinango",
        "Kinangop",
        "Kipipiri",
        "Kipkelion East",
        "Kipkelion West",
        "Kirinyaga Central",
        "Kisauni",
        "Kisumu Central",
        "Kisumu East",
        "Kisumu West",
        "Kitui Central",
        "Kitui East",
        "Kitui Rural",
        "Kitui South",
        "Kitui West",
        "Kitutu Chache North",
        "Kitutu Chache South",
        "Kitutu Masaba",
        "Konoin",
        "Kuresoi North",
        "Kuresoi South",
        "Kuria East",
        "Kuria West",
        "Kwanza",
        "Lafey",
        "Lagdera",
        "Laikipia East",
        "Laikipia North",
        "Laikipia West",
        "Laisamis",
        "Lamu East",
        "Lamu West",
        "Langata",
        "Lari",
        "Likoni",
        "Likuyani",
        "Limuru",
        "Loima",
        "Luanda",
        "Lugari",
        "Lunga Lunga",
        "Lurambi",
        "Maara",
        "Machakos Town",
        "Magarini",
        "Makadara",
        "Makueni",
        "Malava",
        "Malindi",
        "Mandera East",
        "Mandera North",
        "Mandera South",
        "Mandera West",
        "Manyatta",
        "Maragwa",
        "Marakwet East",
        "Marakwet West",
        "Masinga",
        "Matayos",
        "Mathare",
        "Mathioya",
        "Mathira",
        "Matuga",
        "Matungu",
        "Matungulu",
        "Mavoko",
        "Mbooni",
        "Mogotio",
        "Moiben",
        "Molo",
        "Mosop",
        "Moyale",
        "Msambweni",
        "Mt. Elgon",
        "Muhoroni",
        "Mukurweni",
        "Mumias East",
        "Mumias West",
        "Mvita",
        "Mwala",
        "Mwatate",
        "Mwea",
        "Mwingi East",
        "Mwingi North",
        "Mwingi West",
        "Naivasha",
        "Nakuru Town East",
        "Nakuru Town West",
        "Nambale",
        "Nandi Hills",
        "Narok East",
        "Narok North",
        "Narok South",
        "Narok West",
        "Navakholo",
        "Ndaragwa",
        "Ndhiwa",
        "Ndia",
        "Nithi",
        "Njoro",
        "North Horr",
        "North Imenti",
        "North Mugirango",
        "Nyakach",
        "Nyali",
        "Nyando",
        "Nyaribari Chache",
        "Nyaribari Masaba",
        "Nyatike",
        "Nyeri Town",
        "Ol Jorok",
        "Ol Kalou",
        "Othaya",
        "Pokot South",
        "Rabai",
        "Rangwe",
        "Rarieda",
        "Rongai",
        "Rongo",
        "Roysambu",
        "Ruaraka",
        "Ruiru",
        "Runyenjes",
        "Sabatia",
        "Saboti",
        "Saku",
        "Samburu East",
        "Samburu North",
        "Samburu West",
        "Seme",
        "Shinyalu",
        "Siakago",
        "Sigor",
        "Sigowet/Soin",
        "Sirisia",
        "Sotik",
        "South Imenti",
        "South Mugirango",
        "Soy",
        "Starehe",
        "Suba North",
        "Suba South",
        "Subukia",
        "Suna East",
        "Suna West",
        "Tarbaj",
        "Taveta",
        "Teso North",
        "Teso South",
        "Tetu",
        "Tharaka",
        "Thika Town",
        "Tiaty",
        "Tigania East",
        "Tigania West",
        "Tinderet",
        "Tongaren",
        "Turbo",
        "Turkana Central",
        "Turkana East",
        "Turkana North",
        "Turkana South",
        "Turkana West",
        "Ugenya",
        "Ugunja",
        "Uriri",
        "Vihiga",
        "Voi",
        "Wajir East",
        "Wajir North",
        "Wajir South",
        "Wajir West",
        "Webuye East",
        "Webuye West",
        "West Mugirango",
        "Westlands",
        "Wundanyi",
        "Yatta",
      ];

      const KENYAN_COUNTIES = [
        {
          name: "Nairobi",
          population: 4397073,
          lat: -1.286389,
          lng: 36.817223,
        },
        { name: "Kiambu", population: 2417735, lat: -1.1714, lng: 36.8355 },
        { name: "Nakuru", population: 2162202, lat: -0.3031, lng: 36.08 },
        { name: "Kakamega", population: 1867579, lat: 0.2827, lng: 34.7519 },
        { name: "Bungoma", population: 1670570, lat: 0.5635, lng: 34.5605 },
        { name: "Meru", population: 1545714, lat: 0.0471, lng: 37.6456 },
        { name: "Kilifi", population: 1453787, lat: -3.5107, lng: 39.9093 },
        { name: "Mombasa", population: 1208333, lat: -4.0435, lng: 39.6682 },
        { name: "Kisumu", population: 1155574, lat: -0.1022, lng: 34.7617 },
        { name: "Machakos", population: 1416149, lat: -1.5187, lng: 37.2634 },
        { name: "Uasin Gishu", population: 1163186, lat: 0.5204, lng: 35.2699 },
        { name: "Kisii", population: 1266860, lat: -0.6814, lng: 34.7664 },
        { name: "Kitui", population: 1136197, lat: -1.374, lng: 38.018 },
        { name: "Kericho", population: 901777, lat: -0.3677, lng: 35.2831 },
        { name: "Nyeri", population: 759164, lat: -0.4201, lng: 36.9476 },
        { name: "Homa Bay", population: 1131950, lat: -0.5273, lng: 34.4531 },
        { name: "Busia", population: 893681, lat: 0.4608, lng: 34.1115 },
        { name: "Migori", population: 1116436, lat: -1.0634, lng: 34.4731 },
        { name: "Trans Nzoia", population: 990341, lat: 1.0567, lng: 34.9507 },
        { name: "Narok", population: 1157873, lat: -1.0783, lng: 35.8601 },
        { name: "Murang'a", population: 1055299, lat: -0.721, lng: 37.1526 },
        { name: "Makueni", population: 987653, lat: -1.8041, lng: 37.6203 },
        { name: "Nyandarua", population: 638289, lat: -0.4022, lng: 36.603 },
        { name: "Bomet", population: 875689, lat: -0.7813, lng: 35.3418 },
        { name: "Laikipia", population: 518560, lat: 0.3606, lng: 36.7819 },
        { name: "Embu", population: 608599, lat: -0.5399, lng: 37.4574 },
        { name: "Nandi", population: 885711, lat: 0.1836, lng: 35.1269 },
        { name: "Vihiga", population: 590013, lat: 0.051, lng: 34.6949 },
        { name: "Taita Taveta", population: 340671, lat: -3.316, lng: 38.484 },
        { name: "Garissa", population: 841353, lat: -0.4536, lng: 39.6461 },
        { name: "Kwale", population: 866820, lat: -4.1735, lng: 39.4521 },
        { name: "Siaya", population: 993183, lat: -0.0623, lng: 34.2876 },
        { name: "Kirinyaga", population: 610411, lat: -0.6591, lng: 37.3827 },
        { name: "Nyamira", population: 605576, lat: -0.5633, lng: 34.9333 },
        { name: "West Pokot", population: 621241, lat: 1.2381, lng: 35.114 },
        { name: "Samburu", population: 310327, lat: 1.2152, lng: 36.9541 },
        { name: "Tana River", population: 315943, lat: -1.5125, lng: 40.0307 },
        { name: "Lamu", population: 143920, lat: -2.2717, lng: 40.902 },
        { name: "Isiolo", population: 268002, lat: 0.3546, lng: 37.5822 },
        { name: "Marsabit", population: 459785, lat: 2.3359, lng: 37.9909 },
        { name: "Wajir", population: 781263, lat: 1.7471, lng: 40.0573 },
        { name: "Mandera", population: 867457, lat: 3.9373, lng: 41.8569 },
        { name: "Turkana", population: 926976, lat: 3.5822, lng: 35.5081 },
        {
          name: "Elgeyo-Marakwet",
          population: 454480,
          lat: 0.7813,
          lng: 35.5697,
        },
        { name: "Baringo", population: 666763, lat: 0.4666, lng: 35.9666 },
        {
          name: "Tharaka-Nithi",
          population: 393177,
          lat: -0.3087,
          lng: 37.6547,
        },
      ];

      // Road network will be parsed from GeoJSON
      // simulation.roadNodes: array of {id, lat, lng}
      // simulation.roadEdges: array of {from, to, distance}

      // Household icon
      const householdIcon = L.icon({
        iconUrl:
          "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='%23FF9800'%3E%3Cpath d='M10 20v-6h4v6h5v-8h3L12 3 2 12h3v8z'/%3E%3C/svg%3E",
        iconSize: [10, 10],
        iconAnchor: [8, 8],
      });

      // Global simulation constants
      const SPEED_MULTIPLIER = 5; // make agents cover more distance per day

      // Agent class
      class Agent {
        constructor(id, lat, lng, age, constituency, isUrban) {
          this.id = id;
          this.lat = lat;
          this.lng = lng;
          this.age = age;
          this.constituency = constituency;
          this.isUrban = isUrban;

          // Disease status tracking
          this.status = "susceptible";
          this.daysInfected = 0;
          this.incubationTime = 0;
          this.infectiousTime = 0;
          this.symptomsTime = 0;
          this.recoveryTime = 0;
          this.infectionTime = 0;
          this.deathTime = null;

          // Agent characteristics
          this.geneticSusceptibility =
            0.5 +
            (Math.random() - 0.5) *
              2 *
              parseFloat(
                document.getElementById("geneticSusceptibility")?.value || 0.2
              );
          this.comorbidities = this.determineComorbidities();
          this.infectionSeverity = this.determineInfectionSeverity();
          this.immunityLevel = Math.random(); // Natural immunity variation
          this.transmissionMode = null;

          // Movement and behavior
          this.household = null;
          this.workplace = null;
          this.path = [];
          this.currentPathIndex = 0;
          this.speed = this.calculateSpeed();
          this.dailyContacts = this.calculateDailyContacts();
          this.homeLocation = { lat, lng };

          // Intervention status
          this.isSocialDistancing = false;
          this.isWearingMask = false;
          this.isVaccinated = false;
          this.isQuarantined = false;

          // Visual representation
          this.color = this.determineColor();
          this.marker = null;
        }

        determineMovementPattern() {
          if (this.age < 18) return "low_mobility";
          if (this.age >= 65) return "very_low_mobility";
          if (this.isUrban) return "medium_mobility";
          return "low_mobility";
        }

        determineComorbidities() {
          const comorbidities = [];
          if (
            this.age >= 40 &&
            Math.random() < KENYA_DEMOGRAPHICS.comorbidities.hypertension / 100
          ) {
            comorbidities.push("hypertension");
          }
          if (
            this.age >= 30 &&
            Math.random() < KENYA_DEMOGRAPHICS.comorbidities.diabetes / 100
          ) {
            comorbidities.push("diabetes");
          }
          if (
            this.age >= 15 &&
            this.age <= 49 &&
            Math.random() < KENYA_DEMOGRAPHICS.comorbidities.hiv / 100
          ) {
            comorbidities.push("hiv");
          }
          if (
            Math.random() <
            KENYA_DEMOGRAPHICS.comorbidities.tuberculosis / 100
          ) {
            comorbidities.push("tuberculosis");
          }
          return comorbidities;
        }

        determineInfectionSeverity() {
          let severity = "moderate";
          if (this.age < 10) severity = "mild";
          else if (this.age >= 60 || this.comorbidities.length > 0)
            severity = "severe";
          return severity;
        }

        calculateDailyContacts() {
          let baseContacts;
          switch (this.determineMovementPattern()) {
            case "high_mobility":
              baseContacts = this.isUrban ? 20 : 15;
              break;
            case "medium_mobility":
              baseContacts = this.isUrban ? 15 : 10;
              break;
            case "low_mobility":
              baseContacts = this.isUrban ? 10 : 8;
              break;
            case "very_low_mobility":
              baseContacts = this.isUrban ? 5 : 3;
              break;
            default:
              baseContacts = 10;
          }
          baseContacts += Math.floor(KENYA_DEMOGRAPHICS.householdSize * 0.5);
          return baseContacts;
        }

        calculateSpeed() {
          switch (this.determineMovementPattern()) {
            case "high_mobility":
              return 0.001;
            case "medium_mobility":
              return 0.0007;
            case "low_mobility":
              return 0.0004;
            case "very_low_mobility":
              return 0.0002;
            default:
              return 0.0005;
          }
        }

        determineColor() {
          if (this.status === "deceased") return "#1F2937"; // Dark gray for deceased
          if (this.status === "infected") return "#EF4444"; // Red
          if (this.status === "recovered") return "#10B981"; // Green
          if (this.status === "vaccinated") return "#F59E0B"; // Yellow
          return "#3B82F6"; // Blue for susceptible
        }

        chooseNewTarget(roadNodes, roadEdges) {
          // Snap current position to nearest road node
          const snapToNode = (lat, lng, nodes) => {
            let minDist = Infinity,
              nearest = nodes[0];
            for (const n of nodes) {
              const d = Math.pow(lat - n.lat, 2) + Math.pow(lng - n.lng, 2);
              if (d < minDist) {
                minDist = d;
                nearest = n;
              }
            }
            return nearest;
          };
          let target;
          if (this.age < 18 && Math.random() < 0.3) {
            // Go to a random school location near home
            target = {
              lat: this.homeLocation.lat + (Math.random() * 0.05 - 0.025),
              lng: this.homeLocation.lng + (Math.random() * 0.05 - 0.025),
            };
          } else {
            const wanderDistance = this.isUrban ? 0.05 : 0.02;
            target = {
              lat:
                this.homeLocation.lat +
                (Math.random() * 2 - 1) * wanderDistance,
              lng:
                this.homeLocation.lng +
                (Math.random() * 2 - 1) * wanderDistance,
            };
          }
          // Snap start and end to road nodes
          const startNode = snapToNode(this.lat, this.lng, roadNodes);
          const endNode = snapToNode(target.lat, target.lng, roadNodes);
          this.path = this.findPath(startNode, endNode, roadNodes, roadEdges);
          if (!this.path.length) this.path = [endNode];
          this.currentPathIndex = 0;
        }

        findPath(startNode, endNode, roadNodes, roadEdges) {
          // Dijkstra's algorithm (could use A* for speed)
          const openSet = [{ ...startNode, g: 0, f: 0, parent: null }];
          const closedSet = new Set();
          const nodeMap = {};
          roadNodes.forEach((n) => {
            nodeMap[n.key] = n;
          });
          while (openSet.length > 0) {
            openSet.sort((a, b) => a.f - b.f);
            const current = openSet.shift();
            if (current.key === endNode.key) {
              // Reconstruct path
              const path = [];
              let node = current;
              while (node) {
                path.push({ lat: node.lat, lng: node.lng });
                node = node.parent;
              }
              return path.reverse();
            }
            closedSet.add(current.key);
            // Find neighbors
            for (const edge of roadEdges) {
              let neighborKey = null;
              if (edge.from === current.key) neighborKey = edge.to;
              else if (edge.to === current.key) neighborKey = edge.from;
              if (neighborKey && !closedSet.has(neighborKey)) {
                const neighbor = nodeMap[neighborKey];
                if (!neighbor) continue;
                const g = current.g + edge.distance;
                const h = Math.sqrt(
                  Math.pow(neighbor.lat - endNode.lat, 2) +
                    Math.pow(neighbor.lng - endNode.lng, 2)
                );
                const f = g + h;
                if (!openSet.find((n) => n.key === neighbor.key && n.f <= f)) {
                  openSet.push({ ...neighbor, g, f, parent: current });
                }
              }
            }
          }
          // If no path, return direct
          return [{ lat: endNode.lat, lng: endNode.lng }];
        }

        haversine(lat1, lng1, lat2, lng2) {
          const R = 6371e3;
          const φ1 = (lat1 * Math.PI) / 180;
          const φ2 = (lat2 * Math.PI) / 180;
          const Δφ = ((lat2 - lat1) * Math.PI) / 180;
          const Δλ = ((lng2 - lng1) * Math.PI) / 180;

          const a =
            Math.sin(Δφ / 2) * Math.sin(Δφ / 2) +
            Math.cos(φ1) * Math.cos(φ2) * Math.sin(Δλ / 2) * Math.sin(Δλ / 2);
          const c = 2 * Math.atan2(Math.sqrt(a), Math.sqrt(1 - a));
          return (R * c) / 100000;
        }

        move(simulation) {
          // Use simulation.roadNodes and simulation.roadEdges
          if (!this.path.length || this.currentPathIndex >= this.path.length) {
            if (simulation.roadNodes && simulation.roadEdges) {
              this.chooseNewTarget(simulation.roadNodes, simulation.roadEdges);
            } else {
              return;
            }
          }
          const target = this.path[this.currentPathIndex];
          const dLat = target.lat - this.lat;
          const dLng = target.lng - this.lng;
          const distance = Math.sqrt(dLat * dLat + dLng * dLng);
          if (distance < 0.0005) {
            this.lat = target.lat;
            this.lng = target.lng;
            this.currentPathIndex++;
            if (this.currentPathIndex >= this.path.length) {
              if (Math.random() < 0.05) {
                if (simulation.roadNodes && simulation.roadEdges) {
                  this.chooseNewTarget(
                    simulation.roadNodes,
                    simulation.roadEdges
                  );
                }
              }
              return;
            }
          } else {
            const speed =
              this.speed *
              (parseFloat(document.getElementById("mobility").value) / 0.5);
            this.lat += (dLat / distance) * speed;
            this.lng += (dLng / distance) * speed;
          }
          if (this.marker) {
            this.marker.setLatLng([this.lat, this.lng]);
            this.marker.setStyle({ fillColor: this.color });
          }
        }

        applyInterventions(interventionParams) {
          this.isSocialDistancing = interventionParams.socialDistancing;
          this.isWearingMask = interventionParams.maskWearing;
          this.isVaccinated =
            interventionParams.vaccination && Math.random() < 0.6;

          if (this.isVaccinated && this.status === "susceptible") {
            this.status = "vaccinated";
            this.color = this.determineColor();
            if (this.marker) this.marker.setStyle({ fillColor: this.color });
          }

          if (interventionParams.lockdown) {
            this.speed *= 0.3;
            this.dailyContacts = Math.max(3, this.dailyContacts * 0.3);
          } else {
            this.speed = this.calculateSpeed();
            this.dailyContacts = this.calculateDailyContacts();
          }

          if (this.isSocialDistancing) {
            this.dailyContacts *= 0.5;
          }
        }

        spreadInfection(agents, interventionParams, map) {
          if (this.status !== "infected") return;

          const nearbyAgents = agents.filter((a) => {
            if (a.id === this.id || a.status !== "susceptible") return false;
            const distance = map.distance([this.lat, this.lng], [a.lat, a.lng]);
            return distance < 10000;
          });

          nearbyAgents.forEach((a) => {
            if (
              Math.random() <
              this.getTransmissionProbability(a, interventionParams)
            ) {
              a.infect(parseInt(document.getElementById("recoveryTime").value));
            }
          });
        }

        getTransmissionProbability(targetAgent, interventionParams) {
          let probability = parseFloat(
            document.getElementById("transmissionRate").value
          );

          // Apply genetic susceptibility
          probability *=
            (this.geneticSusceptibility + targetAgent.geneticSusceptibility) /
            2;

          // Apply transmission mode modifiers
          const transmissionModes = this.getSelectedTransmissionModes();
          let modeMultiplier = 1.0;

          if (transmissionModes.airborne) modeMultiplier *= 1.2;
          if (transmissionModes.contact) modeMultiplier *= 1.1;
          if (transmissionModes.vector) modeMultiplier *= 0.8; // Depends on vector presence
          if (transmissionModes.waterborne) modeMultiplier *= 0.9; // Depends on water quality
          if (transmissionModes.sexual) modeMultiplier *= 0.3; // Specific contact required

          probability *= modeMultiplier;

          // Apply intervention effects
          if (this.isWearingMask || targetAgent.isWearingMask)
            probability *= 0.4;
          if (this.isSocialDistancing || targetAgent.isSocialDistancing)
            probability *= 0.6;
          if (targetAgent.isVaccinated) probability *= 0.2;
          if (targetAgent.isQuarantined) probability *= 0.1;

          // Environmental factors
          const environmentalFactor = parseFloat(
            document.getElementById("environmentalFactor")?.value || 0.1
          );
          probability *= 1 + environmentalFactor * (Math.random() - 0.5);

          return Math.max(0, Math.min(1, probability));
        }

        getSelectedTransmissionModes() {
          return {
            airborne:
              document.getElementById("airborneTransmission")?.checked || false,
            contact:
              document.getElementById("contactTransmission")?.checked || false,
            vector:
              document.getElementById("vectorTransmission")?.checked || false,
            waterborne:
              document.getElementById("waterborneTransmission")?.checked ||
              false,
            sexual:
              document.getElementById("sexualTransmission")?.checked || false,
          };
        }

        calculateDeathProbability() {
          if (this.status !== "infected") return 0;

          let baseFatalityRate =
            parseFloat(
              document.getElementById("baseFatalityRate")?.value || 2.0
            ) / 100;

          // Age-based mortality multiplier
          let ageMultiplier = 1.0;
          if (this.age < 1) ageMultiplier = 3.0;
          else if (this.age < 5) ageMultiplier = 1.5;
          else if (this.age >= 65) ageMultiplier = 5.0;
          else if (this.age >= 80) ageMultiplier = 10.0;

          // Comorbidity multiplier
          let comorbidityMultiplier = 1.0;
          if (this.comorbidities.includes("diabetes"))
            comorbidityMultiplier *= 2.0;
          if (this.comorbidities.includes("hypertension"))
            comorbidityMultiplier *= 1.8;
          if (this.comorbidities.includes("hiv")) comorbidityMultiplier *= 3.0;
          if (this.comorbidities.includes("tuberculosis"))
            comorbidityMultiplier *= 2.5;

          // Genetic susceptibility
          let geneticMultiplier = 0.5 + this.geneticSusceptibility;

          // Disease progression (higher risk later in infection)
          let progressionMultiplier = 1.0;
          if (this.daysInfected > 7) progressionMultiplier = 1.5;
          if (this.daysInfected > 14) progressionMultiplier = 2.0;

          // Urban vs rural healthcare access
          let healthcareMultiplier = this.isUrban ? 0.7 : 1.3;

          let finalProbability =
            baseFatalityRate *
            ageMultiplier *
            comorbidityMultiplier *
            geneticMultiplier *
            progressionMultiplier *
            healthcareMultiplier;

          // Daily probability (convert from total probability)
          return finalProbability / 30; // Spread over average infection period
        }

        infect(recoveryTime) {
          if (this.status === "susceptible" && !this.isVaccinated) {
            this.status = "infected";
            this.color = this.determineColor();
            this.daysInfected = 0;
            this.incubationTime = parseInt(
              document.getElementById("incubationPeriod")?.value || 5
            );
            this.infectiousTime = 0;
            this.symptomsTime = 0;
            this.recoveryTime = recoveryTime * (1 + Math.random() * 0.5);

            // Determine transmission mode
            const modes = this.getSelectedTransmissionModes();
            const activeModes = Object.keys(modes).filter(
              (mode) => modes[mode]
            );
            if (activeModes.length > 0) {
              this.transmissionMode =
                activeModes[Math.floor(Math.random() * activeModes.length)];
            }

            if (this.infectionSeverity === "severe") this.recoveryTime *= 1.5;
            if (this.marker) this.marker.setStyle({ fillColor: this.color });
          }
        }
      }

      // Simulation class
      class Simulation {
        constructor() {
          this.agents = [];
          this.isRunning = false;
          this.day = 0;
          this.history = [];
          this.chart = null;
          this.map = null;
          this.kenyaLayer = null;
          this.roadsLayer = null;
          this.initializeMap();
          this.initializeControls();
          this.setupChart();
          this.reset();
          // Population will be initialized after county polygons load
        }

        initializeMap() {
          this.map = L.map("map", {
            maxBounds: [
              [4.7, 33.9],
              [-4.7, 41.9],
            ], // Kenya's bounds: NE (4.7, 41.9), SW (-4.7, 33.9)
            maxBoundsViscosity: 1.0,
            minZoom: 6.5,
            maxZoom: 20,
          }).setView([0.036, 37.9062], 8.5);

          L.tileLayer(
            "https://{s}.basemaps.cartocdn.com/rastertiles/voyager/{z}/{x}/{y}{r}.png",
            {
              attribution:
                '© <a href="https://carto.com/attributions">CARTO</a> | © <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a> contributors',
              subdomains: "abcd",
              bounds: [
                [4.7, 33.9],
                [-4.7, 41.9],
              ],
            }
          ).addTo(this.map);

          this.kenyaLayer = L.geoJSON().addTo(this.map);
          fetch("geoBoundaries-KEN-ADM2_simplified.geojson")
            .then((r) => r.json())
            .then((data) => {
              this.countyPolygons = {};
              this._countyPolygonsNormalized = {};
              const normalize = (s) => s.toLowerCase().replace(/[^a-z]/g, "");
              data.features.forEach((f) => {
                const name = f.properties.shapeName;
                if (name) {
                  this.countyPolygons[name] = f;
                  this._countyPolygonsNormalized[normalize(name)] = f;
                }
              });
              this.kenyaLayer
                .addData(data)
                .setStyle({ color: "#555", weight: 1, fillOpacity: 0 });
              this.map.fitBounds(this.kenyaLayer.getBounds());
              this.initializePopulation();
            })
            .catch((err) =>
              console.error("Failed to load county polygons", err)
            );

          // Parse road network from GeoJSON
          this.roadsLayer = L.geoJSON().addTo(this.map);
          fetch("KEN_Roads.geojson")
            .then((response) => response.json())
            .then((data) => {
              this.roadsLayer
                .addData(data)
                .setStyle({ color: "grey", weight: 1, fillOpacity: 0 });
              // Build road graph
              const nodes = {};
              const edges = [];
              let nodeId = 0;
              function coordKey(coord) {
                return coord[0].toFixed(6) + "," + coord[1].toFixed(6);
              }
              data.features.forEach((f) => {
                let lines = [];
                if (f.geometry.type === "LineString")
                  lines = [f.geometry.coordinates];
                else if (f.geometry.type === "MultiLineString")
                  lines = f.geometry.coordinates;
                lines.forEach((line) => {
                  for (let i = 0; i < line.length; i++) {
                    const key = coordKey(line[i]);
                    if (!nodes[key]) {
                      nodes[key] = {
                        id: nodeId++,
                        lat: line[i][1],
                        lng: line[i][0],
                        key,
                      };
                    }
                    if (i > 0) {
                      const prevKey = coordKey(line[i - 1]);
                      edges.push({ from: prevKey, to: key });
                    }
                  }
                });
              });
              // Calculate edge distances
              edges.forEach((e) => {
                const n1 = nodes[e.from];
                const n2 = nodes[e.to];
                e.distance = Math.sqrt(
                  Math.pow(n1.lat - n2.lat, 2) + Math.pow(n1.lng - n2.lng, 2)
                );
              });
              this.roadNodes = Object.values(nodes);
              this.roadEdges = edges;
            });
        }

        initializeControls() {
          // Basic parameters
          document
            .getElementById("populationSize")
            .addEventListener("input", (e) => {
              document.getElementById("populationSizeValue").textContent =
                e.target.value;
            });
          document
            .getElementById("initialInfected")
            .addEventListener("input", (e) => {
              document.getElementById("initialInfectedValue").textContent =
                e.target.value;
            });
          document.getElementById("mobility").addEventListener("input", (e) => {
            document.getElementById("mobilityValue").textContent =
              e.target.value;
          });

          // Disease characteristics
          document
            .getElementById("transmissionRate")
            .addEventListener("input", (e) => {
              document.getElementById("transmissionRateValue").textContent =
                e.target.value;
            });
          document
            .getElementById("incubationPeriod")
            .addEventListener("input", (e) => {
              document.getElementById("incubationPeriodValue").textContent =
                e.target.value;
            });
          document
            .getElementById("infectiousPeriod")
            .addEventListener("input", (e) => {
              document.getElementById("infectiousPeriodValue").textContent =
                e.target.value;
            });
          document
            .getElementById("recoveryTime")
            .addEventListener("input", (e) => {
              document.getElementById("recoveryTimeValue").textContent =
                e.target.value;
            });
          document
            .getElementById("baseFatalityRate")
            .addEventListener("input", (e) => {
              document.getElementById("baseFatalityRateValue").textContent =
                e.target.value;
            });

          // Genetic and environmental factors
          document
            .getElementById("geneticSusceptibility")
            .addEventListener("input", (e) => {
              document.getElementById(
                "geneticSusceptibilityValue"
              ).textContent = e.target.value;
            });
          document
            .getElementById("environmentalFactor")
            .addEventListener("input", (e) => {
              document.getElementById("environmentalFactorValue").textContent =
                e.target.value;
            });
          document
            .getElementById("seasonalVariation")
            .addEventListener("input", (e) => {
              document.getElementById("seasonalVariationValue").textContent =
                e.target.value;
            });

          // Control buttons
          document.getElementById("startBtn").addEventListener("click", () => {
            if (!this.isRunning) {
              this.isRunning = true;
              this.animate();
            }
          });

          document.getElementById("pauseBtn").addEventListener("click", () => {
            this.isRunning = false;
          });

          document.getElementById("resetBtn").addEventListener("click", () => {
            this.reset();
          });

          // Enhanced tooltip with disease information
          this.map.on("mousemove", (e) => {
            const tooltip = document.getElementById("tooltip");
            let showTooltip = false;

            for (const agent of this.agents) {
              const distance = this.map.distance(e.latlng, [
                agent.lat,
                agent.lng,
              ]);
              if (distance < 5000) {
                tooltip.style.display = "block";
                tooltip.style.left = `${e.containerPoint.x + 15}px`;
                tooltip.style.top = `${e.containerPoint.y + 15}px`;

                let statusText =
                  agent.status.charAt(0).toUpperCase() + agent.status.slice(1);
                if (agent.isVaccinated && agent.status !== "vaccinated")
                  statusText += " (Vaccinated)";
                if (agent.isQuarantined) statusText += " (Quarantined)";

                tooltip.innerHTML = `
                  <div class="font-semibold">Agent #${agent.id}</div>
                  <div>Status: <span class="font-medium" style="color: ${
                    agent.color
                  }">${statusText}</span></div>
                  <div>Age: ${agent.age}</div>
                  <div>Location: ${agent.constituency} (${
                  agent.isUrban ? "Urban" : "Rural"
                })</div>
                  <div>Comorbidities: ${
                    agent.comorbidities.join(", ") || "None"
                  }</div>
                  <div>Genetic Susceptibility: ${agent.geneticSusceptibility.toFixed(
                    2
                  )}</div>
                  ${
                    agent.status === "infected"
                      ? `<div>Days Infected: ${agent.daysInfected}</div>`
                      : ""
                  }
                  ${
                    agent.transmissionMode
                      ? `<div>Transmission: ${agent.transmissionMode}</div>`
                      : ""
                  }
                  <div>Daily Contacts: ~${agent.dailyContacts}</div>
                `;
                showTooltip = true;
                break;
              }
            }

            if (!showTooltip) tooltip.style.display = "none";
          });
        }

        setupChart() {
          const ctx = document
            .getElementById("transmissionChart")
            .getContext("2d");
          this.chart = new Chart(ctx, {
            type: "line",
            data: {
              labels: [],
              datasets: [
                {
                  label: "Susceptible",
                  data: [],
                  borderColor: "#3B82F6",
                  backgroundColor: "rgba(59, 130, 246, 0.1)",
                  tension: 0.1,
                  fill: true,
                },
                {
                  label: "Infected",
                  data: [],
                  borderColor: "#EF4444",
                  backgroundColor: "rgba(239, 68, 68, 0.1)",
                  tension: 0.1,
                  fill: true,
                },
                {
                  label: "Recovered",
                  data: [],
                  borderColor: "#10B981",
                  backgroundColor: "rgba(16, 185, 129, 0.1)",
                  tension: 0.1,
                  fill: true,
                },
                {
                  label: "Deceased",
                  data: [],
                  borderColor: "#1F2937",
                  backgroundColor: "rgba(31, 41, 55, 0.1)",
                  tension: 0.1,
                  fill: true,
                },
              ],
            },
            options: {
              responsive: true,
              plugins: {
                legend: { position: "top" },
                tooltip: { mode: "index", intersect: false },
              },
              scales: {
                x: { title: { display: true, text: "Days" } },
                y: {
                  title: { display: true, text: "Number of People" },
                  min: 0,
                },
              },
            },
          });
        }

        initializePopulation() {
          const populationSize = parseInt(
            document.getElementById("populationSize").value
          );
          const initialInfected = parseInt(
            document.getElementById("initialInfected").value
          );
          this.agents.forEach((agent) => {
            if (agent.marker) this.map.removeLayer(agent.marker);
          });
          this.agents = [];

          // Calculate county population proportions
          const totalPopulation = KENYAN_COUNTIES.reduce(
            (sum, county) => sum + county.population,
            0
          );
          const countyProportions = KENYAN_COUNTIES.map((county) => ({
            ...county,
            proportion: county.population / totalPopulation,
          }));

          // Calculate agents per county
          const agentsPerCounty = {};
          const agentsPerConstituency = {};
          let remainingAgents = populationSize;

          console.log("Here");
          console.log("There");

          // dividing the agents among the constituencies
          for (const constituency of constituencies) {
            const agents = Math.round(populationSize / constituencies.length);
            agentsPerConstituency[constituency] = agents;
            remainingAgents -= agents;
          }

          // adding the remaining agents to Starehe
          if (remainingAgents > 0)
            agentsPerConstituency["Starehe"] += remainingAgents;

          // for constituency in
          /*
          for (const county of countyProportions) {
            const agents = Math.round(populationSize * county.proportion);
            agentsPerCounty[county.name] = Math.min(agents, remainingAgents);
            remainingAgents -= agents;
          }
          // Distribute remaining agents to Nairobi (highest population)
          if (remainingAgents > 0) {
            agentsPerCounty["Nairobi"] += remainingAgents;
          }
          */

          const householdCount = Math.ceil(
            populationSize / KENYA_DEMOGRAPHICS.householdSize
          );
          const households = [];

          for (const constituency of constituencies) {
            const constituencyHouseholdCount = Math.ceil(
              agentsPerConstituency[constituency] /
                KENYA_DEMOGRAPHICS.householdSize
            );
            const normalize = (s) => s.toLowerCase().replace(/[^a-z]/g, "");
            const polygon = this.countyPolygons
              ? this.countyPolygons[constituency]
              : null;

            if (!polygon && this._countyPolygonsNormalized)
              polygon =
                this._countyPolygonNormalized[normalize(constituency.name)] ||
                null;

            for (let i = 0; i < constituencyHouseholdCount; i++) {
              const isUrban =
                Math.random() < KENYA_DEMOGRAPHICS.urbanRuralSplit.urban / 100;
              let location;
              if (polygon) {
                const pt = randomPointInPolygon(polygon);
                location = { lat: pt.lat, lng: pt.lng };
              } else {
                console.warn(`Polygon Missing for ${constituency}`);
                const variation = isUrban ? 0.3 : 0.5;
                location = {
                  lat:
                    constituency.lat +
                    (Math.random() * variation - variation / 2),
                  lng:
                    constituency.lng +
                    (Math.random() * variation - variation / 2),
                };
              }
              households.push({
                location,
                isUrban,
                constituency: constituency,
              });
            }
          }

          // Add household markers
          if (!this.householdsLayer) {
            this.householdsLayer = L.layerGroup().addTo(this.map);
          } else {
            this.householdsLayer.clearLayers();
          }
          households.forEach((h) => {
            L.marker([h.location.lat, h.location.lng], {
              icon: householdIcon,
              interactive: false,
            }).addTo(this.householdsLayer);
          });

          // Create agents within households
          let agentId = 0;
          for (const household of households) {
            const constituencyAgents =
              agentsPerConstituency[household.constituency] || 0;
            console.log(constituencyAgents);
            if (constituencyAgents <= 0) continue;
            const householdSize = Math.min(
              Math.floor(
                KENYA_DEMOGRAPHICS.householdSize * (0.8 + Math.random() * 0.4)
              ),
              constituencyAgents,
              populationSize - this.agents.length
            );

            for (let i = 0; i < householdSize; i++) {
              const age = this.generateAge();

              const variation = 0.001;
              const lat =
                household.location.lat +
                (Math.random() * variation - variation / 2);
              const lng =
                household.location.lng +
                (Math.random() * variation - variation / 2);

              const agent = new Agent(
                agentId++,
                lat,
                lng,
                age,
                household.constituency,
                household.isUrban
              );
              agent.homeLocation = {
                lat: household.location.lat,
                lng: household.location.lng,
              };
              agent.marker = L.circleMarker([lat, lng], {
                radius: 3,
                fillColor: agent.color,
                color: "#000",
                weight: 1,
                opacity: 1,
                fillOpacity: 0.8,
              })
                .addTo(this.map)
                .on("mouseover", (e) => {
                  const tooltip = document.getElementById("tooltip");
                  tooltip.innerHTML = `
                    <div><strong>Agent #${agent.id}</strong></div>
                    <div>Status: ${agent.status}</div>
                    <div>Age: ${agent.age}</div>
                    <div>County: ${agent.constituency}</div>

                  `;
                  tooltip.style.display = "block";
                })
                .on("mousemove", (e) => {
                  const tooltip = document.getElementById("tooltip");
                  tooltip.style.left = e.originalEvent.pageX + 15 + "px";
                  tooltip.style.top = e.originalEvent.pageY + 15 + "px";
                })
                .on("mouseout", () => {
                  const tooltip = document.getElementById("tooltip");
                  tooltip.style.display = "none";
                });
              this.agents.push(agent);
              console.log(agent);
              agentsPerConstituency[household.constituency]--;
            }
          }

          for (let i = 0; i < initialInfected; i++) {
            const idx = Math.floor(Math.random() * this.agents.length);
            this.agents[idx].infect(
              parseInt(document.getElementById("recoveryTime").value)
            );
          }

          this.updateStats();
          this.day = 0;
          this.history = [];
          this.updateChart();
        }

        weightedRandom(items) {
          const totalWeight = items.reduce(
            (sum, item) => sum + item.population,
            0
          );
          let random = Math.random() * totalWeight;
          for (const item of items) {
            if (random < item.population) return item;
            random -= item.population;
          }
          return items[0];
        }

        generateAge() {
          const random = Math.random() * 100;
          let cumulative = 0;
          for (const group of KENYA_DEMOGRAPHICS.ageDistribution) {
            cumulative += group.percent;
            if (random <= cumulative) {
              return (
                group.min +
                Math.floor(Math.random() * (group.max - group.min + 1))
              );
            }
          }
          return 30;
        }

        update() {
          if (!this.isRunning) return;

          this.day++;
          const interventionParams = {
            socialDistancing:
              document.getElementById("socialDistancing").checked,
            maskWearing: document.getElementById("maskWearing").checked,
            lockdown: document.getElementById("lockdown").checked,
            vaccination: document.getElementById("vaccination").checked,
            quarantine: document.getElementById("quarantine")?.checked || false,
          };

          for (const agent of this.agents) {
            // Skip processing for deceased agents
            if (agent.status === "deceased") continue;

            if (agent.status === "infected") {
              agent.daysInfected++;
              agent.infectionTime++;
              agent.symptomsTime++;
              agent.infectiousTime++;

              // Death probability calculation
              const deathProb = agent.calculateDeathProbability();
              if (Math.random() < deathProb) {
                agent.status = "deceased";
                agent.deathTime = this.day;
                agent.color = agent.determineColor();
                if (agent.marker)
                  agent.marker.setStyle({ fillColor: agent.color });
                continue; // Skip further processing for deceased agents
              }

              // Recovery logic
              if (agent.daysInfected >= agent.recoveryTime) {
                agent.status = "recovered";
                agent.color = agent.determineColor();
                if (agent.marker)
                  agent.marker.setStyle({ fillColor: agent.color });
              }
            }

            // Apply interventions and movement (only for living agents)
            agent.applyInterventions(interventionParams);
            agent.move(this);

            // Disease transmission (only from infected living agents)
            if (agent.status === "infected") {
              agent.spreadInfection(this.agents, interventionParams, this.map);
            }
          }

          this.updateStats();
          this.history.push(this.getStatusCounts());
          if (this.day % 5 === 0 || this.day === 1) this.updateChart();
        }

        animate() {
          if (!this.isRunning) return;
          this.update();
          requestAnimationFrame(() => this.animate());
        }

        updateStats() {
          const counts = this.getStatusCounts();
          document.getElementById("totalPopulation").textContent =
            this.agents.length;
          document.getElementById("susceptibleCount").textContent =
            counts.susceptible;
          document.getElementById("infectedCount").textContent =
            counts.infected;
          document.getElementById("recoveredCount").textContent =
            counts.recovered;
          document.getElementById("deceasedCount").textContent =
            counts.deceased;
        }

        getStatusCounts() {
          let susceptible = 0,
            infected = 0,
            recovered = 0,
            deceased = 0;
          for (const agent of this.agents) {
            if (agent.status === "susceptible") susceptible++;
            else if (agent.status === "infected") infected++;
            else if (
              agent.status === "recovered" ||
              agent.status === "vaccinated"
            )
              recovered++;
            else if (agent.status === "deceased") deceased++;
          }
          return { susceptible, infected, recovered, deceased };
        }

        updateChart() {
          const labels = Array.from(
            { length: this.history.length },
            (_, i) => i + 1
          );
          const susceptibleData = this.history.map((day) => day.susceptible);
          const infectedData = this.history.map((day) => day.infected);
          const recoveredData = this.history.map((day) => day.recovered);
          const deceasedData = this.history.map((day) => day.deceased);

          this.chart.data.labels = labels;
          this.chart.data.datasets[0].data = susceptibleData;
          this.chart.data.datasets[1].data = infectedData;
          this.chart.data.datasets[2].data = recoveredData;
          this.chart.data.datasets[3].data = deceasedData;
          this.chart.update();
        }

        reset() {
          this.isRunning = false;
          this.initializePopulation();
          this.history = [];
          this.day = 0;
          this.updateChart();
        }
      }

      function randomPointInPolygon(polygon) {
        const bbox = turf.bbox(polygon);
        let point;
        let attempts = 0;
        do {
          const lng = Math.random() * (bbox[2] - bbox[0]) + bbox[0];
          const lat = Math.random() * (bbox[3] - bbox[1]) + bbox[1];
          point = turf.point([lng, lat]);
          attempts++;
          if (attempts > 1000)
            throw new Error("Failed to find point in polygon");
        } while (!turf.booleanPointInPolygon(point, polygon));
        return {
          lat: point.geometry.coordinates[1],
          lng: point.geometry.coordinates[0],
        };
      }

      // Initialize simulation
      const simulation = new Simulation();
    </script>
  </body>
</html>
