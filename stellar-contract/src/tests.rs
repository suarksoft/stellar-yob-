#[cfg(test)]
mod test {
    use crate::expense_contract::*;
    use soroban_sdk::{testutils::Address as _, Address, Env, String, Vec};

    #[test]
    fn test_initialize_contract() {
        let env = Env::default();
        let contract_id = env.register_contract(None, ExpenseContract);
        let client = ExpenseContractClient::new(&env, &contract_id);
        
        // Test initialization
        let result = client.initialize();
        assert_eq!(result, true);
        
        // Test already initialized
        let result2 = client.initialize();
        assert_eq!(result2, false);
    }

    #[test]
    fn test_create_group() {
        let env = Env::default();
        let contract_id = env.register_contract(None, ExpenseContract);
        let client = ExpenseContractClient::new(&env, &contract_id);
        let creator = Address::generate(&env);
        
        // Initialize contract
        client.initialize();
        
        // Mock auth for creator
        env.mock_all_auths();
        
        // Create group
        let group_id = client.create_group(
            &creator,
            &String::from_str(&env, "Test Trip")
        );
        
        assert_eq!(group_id, 1);
        
        // Get group and verify
        let group = client.get_group(&group_id);
        assert_eq!(group.id, 1);
        assert_eq!(group.name, String::from_str(&env, "Test Trip"));
        assert_eq!(group.creator, creator);
        assert_eq!(group.members.len(), 1);
        assert_eq!(group.members.get(0).unwrap(), creator);
    }

    #[test]
    fn test_add_member() {
        let env = Env::default();
        let contract_id = env.register_contract(None, ExpenseContract);
        let client = ExpenseContractClient::new(&env, &contract_id);
        let creator = Address::generate(&env);
        let member = Address::generate(&env);
        
        // Initialize and create group
        client.initialize();
        env.mock_all_auths();
        
        let group_id = client.create_group(
            &creator,
            &String::from_str(&env, "Test Trip")
        );
        
        // Add member
        let result = client.add_member(
            &creator,
            &group_id,
            &member
        );
        
        assert_eq!(result, true);
        
        // Verify member was added
        let group = client.get_group(&group_id);
        assert_eq!(group.members.len(), 2);
        assert!(group.members.contains(&member));
    }

    #[test]
    fn test_add_expense() {
        let env = Env::default();
        let contract_id = env.register_contract(None, ExpenseContract);
        let client = ExpenseContractClient::new(&env, &contract_id);
        let creator = Address::generate(&env);
        let member1 = Address::generate(&env);
        let member2 = Address::generate(&env);
        
        // Initialize and create group
        client.initialize();
        env.mock_all_auths();
        
        let group_id = client.create_group(
            &creator,
            &String::from_str(&env, "Test Trip")
        );
        
        // Add members
        client.add_member(&creator, &group_id, &member1);
        client.add_member(&creator, &group_id, &member2);
        
        // Create participants vector
        let mut participants = Vec::new(&env);
        participants.push_back(creator.clone());
        participants.push_back(member1.clone());
        participants.push_back(member2.clone());
        
        // Add expense
        let expense_id = client.add_expense(
            &creator,
            &group_id,
            &String::from_str(&env, "Dinner"),
            &300_0000000, // 300 XLM (in stroops)
            &participants
        );
        
        assert_eq!(expense_id, 1);
        
        // Verify expense
        let expense = client.get_expense(&expense_id);
        assert_eq!(expense.id, 1);
        assert_eq!(expense.group_id, group_id);
        assert_eq!(expense.title, String::from_str(&env, "Dinner"));
        assert_eq!(expense.amount, 300_0000000);
        assert_eq!(expense.paid_by, creator);
        assert_eq!(expense.participants.len(), 3);
    }

    #[test]
    fn test_calculate_settlements() {
        let env = Env::default();
        let contract_id = env.register_contract(None, ExpenseContract);
        let client = ExpenseContractClient::new(&env, &contract_id);
        let alice = Address::generate(&env);
        let bob = Address::generate(&env);
        let charlie = Address::generate(&env);
        
        // Initialize and create group
        client.initialize();
        env.mock_all_auths();
        
        let group_id = client.create_group(
            &alice,
            &String::from_str(&env, "Test Trip")
        );
        
        // Add members
        client.add_member(&alice, &group_id, &bob);
        client.add_member(&alice, &group_id, &charlie);
        
        // Add expense: Alice pays 300 XLM for dinner (all 3 participate)
        let mut participants = Vec::new(&env);
        participants.push_back(alice.clone());
        participants.push_back(bob.clone());
        participants.push_back(charlie.clone());
        
        client.add_expense(
            &alice,
            &group_id,
            &String::from_str(&env, "Dinner"),
            &300_0000000, // 300 XLM
            &participants
        );
        
        // Add expense: Bob pays 150 XLM for taxi (Bob and Charlie)
        let mut taxi_participants = Vec::new(&env);
        taxi_participants.push_back(bob.clone());
        taxi_participants.push_back(charlie.clone());
        
        client.add_expense(
            &bob,
            &group_id,
            &String::from_str(&env, "Taxi"),
            &150_0000000, // 150 XLM
            &taxi_participants
        );
        
        // Calculate settlements
        let settlements = client.calculate_settlements(&group_id);
        
        // Verify settlements exist
        assert!(settlements.len() > 0);
        
        // Verify settlements make sense
        let mut total_settlements = 0i128;
        for settlement in settlements.iter() {
            total_settlements += settlement.amount;
        }
        assert!(total_settlements > 0);
    }

    #[test]
    fn test_get_group_total() {
        let env = Env::default();
        let contract_id = env.register_contract(None, ExpenseContract);
        let client = ExpenseContractClient::new(&env, &contract_id);
        let creator = Address::generate(&env);
        
        // Initialize and create group
        client.initialize();
        env.mock_all_auths();
        
        let group_id = client.create_group(
            &creator,
            &String::from_str(&env, "Test Trip")
        );
        
        // Add some expenses
        let mut participants = Vec::new(&env);
        participants.push_back(creator.clone());
        
        client.add_expense(
            &creator,
            &group_id,
            &String::from_str(&env, "Expense 1"),
            &100_0000000,
            &participants
        );
        
        client.add_expense(
            &creator,
            &group_id,
            &String::from_str(&env, "Expense 2"),
            &200_0000000,
            &participants
        );
        
        // Check total
        let total = client.get_group_total(&group_id);
        assert_eq!(total, 300_0000000); // 300 XLM
    }
}