
undefined4 FUN_6f115480(int param_1,int param_2,float param_3)

{
  int iVar1;
  undefined4 *puVar2;
  undefined4 *puVar3;
  int iVar4;
  undefined4 uVar5;
  int iVar6;
  float *pfVar7;
  undefined4 local_3c;
  undefined4 local_38;
  int local_34;
  int local_30;
  int local_10;
  int local_c;
  float local_8;
  
  local_c = param_1 + 4;
  FUN_6f053a90();
  FUN_6f052f30();
  FUN_6f053a90();
  FUN_6f052f30();
  local_8 = DAT_6fbb81d8;
  local_34 = 0;
  local_30 = 0;
  if (DAT_6fbb81d8 < param_3) {
    local_10 = param_2 + 4;
    do {
      iVar1 = local_30;
      iVar6 = local_34;
      puVar2 = (undefined4 *)FUN_6f0527e0(&local_8);
      puVar3 = (undefined4 *)FUN_6f0527e0(&local_8);
      local_3c = *puVar3;
      local_38 = *puVar2;
      FUN_6f0529d0(&local_38);
      FUN_6f0529d0(&local_3c);
      FUN_6f053a90();
      iVar4 = FUN_6f052f30();
      FUN_6f053a90();
      local_34 = FUN_6f052f30();
      local_30 = iVar4;
      if ((iVar6 != local_34) || (iVar1 != iVar4)) {
        uVar5 = FUN_6f114090();
        switch(DAT_6fbc5fe8) {
        case 0:
          iVar6 = FUN_6f0f5ba0(&local_34,uVar5);
          break;
        case 1:
          iVar6 = FUN_6f0f5d90(&local_34,uVar5);
          break;
        case 2:
          iVar6 = FUN_6f0f60d0(&local_34,uVar5);
          break;
        case 3:
          iVar6 = FUN_6f0f6420(&local_34,uVar5);
          break;
        default:
          goto switchD_6f115588_default;
        }
        if (iVar6 == 0) {
switchD_6f115588_default:
          return 0;
        }
      }
      pfVar7 = (float *)FUN_6f0529d0(&DAT_6fbb81d8);
      local_8 = *pfVar7;
    } while (local_8 < param_3);
  }
  return 1;
}

