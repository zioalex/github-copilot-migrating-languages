
GREEN='\033[0;32m'
RED='\033[0;31m'
RESET='\033[0m' # No Color

test_endpoint() {
    local url=$1
    local expected_status=$2
    local description=$3

    printf "[TEST] %-50s" "${description}"
    actual_status=$(curl -o /dev/null -s -w "%{http_code}" ${url})
    if [ "${actual_status}" -eq "${expected_status}" ]; then
        printf "${GREEN}[PASS]${RESET}\n"
    else
        printf "${RED}[FAIL]${RESET}\n\t- Expected: ${expected_status}, Got: ${actual_status}\n"
    fi
}

echo "\n==================== BASIC ENDPOINTS ===================="
test_endpoint "http://localhost:8000/" 307 "root endpoint (redirects to /docs)"
test_endpoint "http://localhost:8000/docs" 200 "/docs endpoint (OpenAPI UI)"
test_endpoint "http://localhost:8000/countries" 200 "countries endpoint (list all countries)"

echo "\n==================== VALID DATA ENDPOINTS ===================="
test_endpoint "http://localhost:8000/countries/England/London/January" 200 "England/London/January"
test_endpoint "http://localhost:8000/countries/France/Paris/June" 200 "France/Paris/June"
test_endpoint "http://localhost:8000/countries/Germany/Berlin/December" 200 "Germany/Berlin/December"
test_endpoint "http://localhost:8000/countries/Peru/Lima/August" 200 "Peru/Lima/August"
test_endpoint "http://localhost:8000/countries/Portugal/Lisbon/May" 200 "Portugal/Lisbon/May"
test_endpoint "http://localhost:8000/countries/Portugal/Porto/October" 200 "Portugal/Porto/October"
test_endpoint "http://localhost:8000/countries/Italy/Montepulciano/July" 200 "Italy/Montepulciano/July"
test_endpoint "http://localhost:8000/countries/Spain/Seville/June" 200 "Spain/Seville/June"

echo "\n==================== ERROR CASES ===================="
test_endpoint "http://localhost:8000/countries/Atlantis/Nowhere/January" 422 "invalid country returns error"
test_endpoint "http://localhost:8000/countries/England/Nowhere/January" 422 "invalid city returns error"
test_endpoint "http://localhost:8000/countries/England/London/NotAMonth" 422 "invalid month returns error"
test_endpoint "http://localhost:8000/unknown" 404 "unknown endpoint returns 404"

echo "\n==================== PARAMETER EDGE CASES ===================="
test_endpoint "http://localhost:8000/countries/England/London/" 404 "missing month parameter returns 404"
test_endpoint "http://localhost:8000/countries/England/" 404 "missing city and month returns 404"
test_endpoint "http://localhost:8000/countries/" 307 "missing country, city, and month returns 307 (redirect to /docs)"

echo "\n==================== CASE SENSITIVITY ===================="
test_endpoint "http://localhost:8000/countries/england/london/january" 422 "lowercase country/city/month returns error"
test_endpoint "http://localhost:8000/countries/ENGLAND/LONDON/JANUARY" 422 "uppercase country/city/month returns error"

echo "\n==================== RESPONSE CONTENT ===================="
echo "[TEST] response content for England/London/January"
resp=$(curl -s http://localhost:8000/countries/England/London/January | tr -d '[:space:]')
if [[ "$resp" == *'"high":45'* && "$resp" == *'"low":36'* ]]; then
    printf "${GREEN}[PASS]${RESET}\n"
else
    printf "${RED}[FAIL]${RESET}\n\t- Response: $resp\n"
fi

echo "\n==================== NON-GET METHODS ===================="
for method in POST PUT DELETE; do
    printf "[TEST] /countries/England/London/January with $method method"
    status=$(curl -o /dev/null -s -w "%{http_code}" -X $method http://localhost:8000/countries/England/London/January)
    if [ "$status" -eq 405 ]; then
        printf "${GREEN}[PASS]${RESET}\n"
    else
        printf "${RED}[FAIL]${RESET}\n\t- Expected: 405, Got: $status\n"
    fi
done

echo "\n==================== MALFORMED INPUT ===================="
test_endpoint "http://localhost:8000/countries/England/London/$(printf 'A%.0s' {1..1000})" 422 "excessively long month returns error"
test_endpoint "http://localhost:8000/countries/England/London/!@#$%^&*()" 422 "malformed month returns error"
test_endpoint "http://localhost:8000/countries/England/London/NotAMonth" 422 "invalid month returns error (repeat)"
test_endpoint "http://localhost:8000/unknown" 404 "unknown endpoint returns 404 (repeat)"
